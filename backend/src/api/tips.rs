//! Tip handlers.
//!
//! The off-chain tip path is implemented as `send_tip_tx` which takes a
//! caller-owned transaction. The HTTP route wraps it in `begin()`; the
//! DM tip-message path (`api::messages`) joins the same tx so that the
//! tip record + the message row land atomically.
use axum::{extract::State, Json};
use serde::Deserialize;
use sqlx::{Postgres, Transaction};
use uuid::Uuid;
use crate::{AppError, AppResult, AppState, models::ApiResponse};
use crate::api::middleware::AuthUser;

/// Smallest tip accepted (audit M-L3): below this the 10 % platform share
/// rounds to nothing at 8 decimals and the ledger fills with noise.
pub const MIN_TIP_AMOUNT: f64 = 0.01;
/// Platform share of every tip and pay-per-view purchase, in percent.
pub const PLATFORM_FEE_PCT: f64 = 10.0;

#[derive(Debug, Deserialize)]
pub struct SendTipRequest {
    pub to_address: String,
    pub amount: String,
    pub currency: String,
    pub post_id: Option<Uuid>,
    pub tx_hash: Option<String>,
}

/// Economic kind of a points transfer made through `send_tip_tx`. The 90/10
/// split is identical for both kinds. The journal and `fee_ledger` record the
/// kind so a pay-per-view purchase, a consumer purchase of digital content
/// (F7), stays distinguishable from a voluntary tip in every export.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum TipKind { Tip, PayPerView }

/// Inserts the tip + fee ledger entry and adjusts the sender / fee
/// wallet balances *inside the caller's transaction*. Returns the new
/// tip's id.
///
/// Pre-conditions enforced inline:
/// - sender has enough YEET
/// - sender != recipient
/// - currency is BNB or YEET
#[allow(clippy::too_many_arguments)]
pub(crate) async fn send_tip_tx(
    tx: &mut Transaction<'_, Postgres>,
    from_id: Uuid,
    to_id: Uuid,
    post_id: Option<Uuid>,
    amount_str: &str,
    currency: &str,
    tx_hash: Option<&str>,
    kind: TipKind,
) -> AppResult<Uuid> {
    // Points move only in YEET units. A "BNB" tip used to debit the sender's
    // points for an unverified on-chain claim and journal a phantom credit
    // (audit M-H3); on-chain tips are indexed from the contract instead.
    if currency != "YEET" {
        return Err(AppError::Validation("Only YEET points tips are supported here".into()));
    }
    // NaN/inf parse as f64 and slip past "< balance" checks (audit M-C1):
    // insist on a finite positive number and work in 8-decimal units.
    let amount_val: f64 = amount_str.trim().parse::<f64>().ok()
        .filter(|v| v.is_finite() && *v > 0.0)
        .map(|v| (v * 1e8).round() / 1e8)
        .filter(|v| *v > 0.0 && *v <= 1e9)
        .ok_or_else(|| AppError::Validation("Amount must be a positive number".into()))?;
    // Dust floor (audit M-L3): below 0.01 the 10 % platform share rounds
    // to nothing at 8 decimals and the ledger fills with noise.
    if amount_val < MIN_TIP_AMOUNT {
        return Err(AppError::Validation(format!("Minimum tip is {MIN_TIP_AMOUNT}")));
    }
    if from_id == to_id {
        return Err(AppError::Validation("Cannot tip yourself".into()));
    }

    // Lock sender row to prevent concurrent over-spend.
    let balance: f64 = sqlx::query_scalar(
        "SELECT COALESCE(yeet_token_balance, 0)::float8 FROM users WHERE id = $1 FOR UPDATE"
    )
    .bind(from_id)
    .fetch_one(&mut **tx)
    .await
    .map_err(AppError::Database)?;
    if balance < amount_val {
        return Err(AppError::Validation("Insufficient points".into()));
    }

    // Split in 8-decimal units so creator + platform == amount exactly.
    let creator_amount = (amount_val * (1.0 - PLATFORM_FEE_PCT / 100.0) * 1e8).round() / 1e8;
    let platform_cut   = ((amount_val - creator_amount) * 1e8).round() / 1e8;

    let tip_id: Uuid = sqlx::query_scalar(
        "INSERT INTO tips (from_user_id, to_user_id, post_id, amount, creator_amount, platform_cut, currency, tx_hash) VALUES ($1, $2, $3, $4, $5, $6, $7, $8) RETURNING id"
    )
    .bind(from_id).bind(to_id).bind(post_id)
    // numeric(20,8) columns: bind as float8 (text binds fail the insert —
    // "column amount is of type numeric but expression is of type text").
    .bind(amount_val)
    .bind(creator_amount).bind(platform_cut)
    .bind(currency).bind(tx_hash)
    .fetch_one(&mut **tx)
    .await
    .map_err(AppError::Database)?;

    // Keep the post's tip total in step: the feed reads posts.tip_total_yeet,
    // and nothing ever wrote it, so the tip button always showed 0.
    if let (TipKind::Tip, Some(pid)) = (&kind, post_id) {
        sqlx::query("UPDATE posts SET tip_total_yeet = COALESCE(tip_total_yeet, 0) + $1 WHERE id = $2")
            .bind(amount_val).bind(pid)
            .execute(&mut **tx).await.map_err(AppError::Database)?;
    }

    let fee_source = match kind { TipKind::Tip => "tip", TipKind::PayPerView => "ppv" };
    sqlx::query(
        "INSERT INTO fee_ledger (source_type, source_id, gross_amount, fee_amount, creator_amount)
         VALUES ($5, $1, $2, $3, $4)"
    )
    .bind(tip_id).bind(amount_val).bind(platform_cut).bind(creator_amount).bind(fee_source)
    .execute(&mut **tx).await.map_err(AppError::Database)?;

    sqlx::query(
        "UPDATE fee_wallet_balance SET total_yeet = total_yeet + $1 WHERE id = 1"
    )
    .bind(platform_cut)
    .execute(&mut **tx).await.map_err(AppError::Database)?;

    sqlx::query(
        "UPDATE users SET yeet_token_balance = yeet_token_balance - $1 WHERE id = $2"
    )
    .bind(amount_val).bind(from_id)
    .execute(&mut **tx).await.map_err(AppError::Database)?;

    // Credit the recipient for YEET tips (off-chain ledger).
    if currency == "YEET" {
        sqlx::query(
            "UPDATE users SET yeet_token_balance = yeet_token_balance + $1 WHERE id = $2"
        )
        .bind(creator_amount).bind(to_id)
        .execute(&mut **tx).await.map_err(AppError::Database)?;
    }

    // Append to the transaction ledger (atomic with the balance moves).
    use crate::services::ledger::{self, NewEntry, tx_type, asset};
    let rid = post_id.map(|p| p.to_string());
    let (t_sent, t_recv, what, fee_desc) = match kind {
        TipKind::Tip => (tx_type::TIP_SENT, tx_type::TIP_RECEIVED, "tip", "platform fee (10%)"),
        TipKind::PayPerView => (tx_type::PPV_PURCHASE, tx_type::PPV_EARNING, "pay-per-view unlock", "platform fee (10%, pay-per-view)"),
    };
    let desc = rid.as_ref().map(|p| format!("{what} on post {p}"));
    ledger::record_in_tx(tx, NewEntry {
        tx_type: t_sent.into(), asset: asset::POINTS.into(),
        amount: -amount_val, fee_amount: platform_cut,
        user_id: Some(from_id), counterparty_id: Some(to_id),
        reference_type: Some("tip".into()), reference_id: Some(tip_id.to_string()),
        description: desc.clone(),
        ..Default::default()
    }).await?;
    ledger::record_in_tx(tx, NewEntry {
        tx_type: t_recv.into(), asset: asset::POINTS.into(),
        amount: creator_amount, fee_amount: 0.0,
        user_id: Some(to_id), counterparty_id: Some(from_id),
        reference_type: Some("tip".into()), reference_id: Some(tip_id.to_string()),
        description: desc,
        ..Default::default()
    }).await?;
    ledger::record_in_tx(tx, NewEntry {
        tx_type: tx_type::PLATFORM_FEE.into(), asset: asset::POINTS.into(),
        amount: platform_cut, fee_amount: 0.0,
        user_id: None, counterparty_id: Some(from_id),
        reference_type: Some("tip".into()), reference_id: Some(tip_id.to_string()),
        description: Some(fee_desc.into()),
        ..Default::default()
    }).await?;

    Ok(tip_id)
}

pub async fn send_tip(
    State(state): State<AppState>,
    auth: AuthUser,
    Json(req): Json<SendTipRequest>,
) -> AppResult<Json<ApiResponse<Uuid>>> {
    // Resolve sender id
    let from_id: Uuid = if auth.address.starts_with("email:") {
        let id_str = auth.address.trim_start_matches("email:");
        Uuid::parse_str(id_str).map_err(|_| AppError::Validation("Invalid user id".into()))?
    } else {
        sqlx::query_scalar("SELECT id FROM users WHERE wallet_address = $1")
            .bind(&auth.address)
            .fetch_optional(state.db.pool())
            .await
            .map_err(AppError::Database)?
            .ok_or_else(|| AppError::NotFound("Sender not found".into()))?
    };

    // Resolve recipient (UUID or wallet)
    let to_id: Uuid = if let Ok(uid) = Uuid::parse_str(&req.to_address) {
        uid
    } else {
        sqlx::query_scalar("SELECT id FROM users WHERE wallet_address = $1")
            .bind(req.to_address.to_lowercase())
            .fetch_optional(state.db.pool())
            .await
            .map_err(AppError::Database)?
            .ok_or_else(|| AppError::NotFound("Recipient not found".into()))?
    };

    // Refuse if either party has blocked the other.
    if crate::api::blocks::either_blocks(state.db.pool(), from_id, to_id).await? {
        return Err(AppError::Forbidden("Blocked".into()));
    }

    let mut tx = state.db.pool().begin().await.map_err(AppError::Database)?;
    let tip_id = send_tip_tx(
        &mut tx, from_id, to_id, req.post_id,
        &req.amount, &req.currency, req.tx_hash.as_deref(), TipKind::Tip,
    ).await?;
    tx.commit().await.map_err(AppError::Database)?;

    // Notify recipient after the tx has settled. Best-effort.
    let actor = sqlx::query_scalar::<_, Option<String>>(
        "SELECT COALESCE(display_name, username) FROM users WHERE id = $1"
    ).bind(from_id).fetch_optional(state.db.pool()).await
     .ok().flatten().flatten().unwrap_or_else(|| "Someone".into());
    crate::api::notifications::notify(
        state.db.pool(), to_id, Some(from_id),
        "tip",
        &format!("{} tipped you {} {}", actor, req.amount, req.currency),
        req.post_id,
    ).await;

    Ok(Json(ApiResponse::ok(tip_id)))
}
