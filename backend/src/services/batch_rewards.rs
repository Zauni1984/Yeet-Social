use anyhow::Result;
use alloy::{
    primitives::{Address, B256, U256},
    providers::{Provider, ProviderBuilder},
    signers::{local::PrivateKeySigner, Signer},
    sol,
};
use tokio::time::{interval, Duration};
use tracing::{info, error, warn};

use crate::AppState;

#[derive(sqlx::FromRow)]
struct DueScheduledPost {
    id: uuid::Uuid,
    author_id: uuid::Uuid,
    content: String,
    media_url: Option<String>,
    is_adult: bool,
    is_nft: bool,
    nft_price_yeet: Option<f64>,
    is_permanent: bool,
    ppv_price_yeet: Option<f64>,
    publish_at: chrono::DateTime<chrono::Utc>,
}

/// Batch reward job: runs every hour, collects pending off-chain
/// rewards from DB and submits a single batchMintRewards tx to BSC.
/// This keeps gas costs minimal (1 tx per hour instead of per action).
pub async fn start_reward_batch_job(state: AppState) {
    let privkey = match std::env::var("REWARDS_MINTER_PRIVKEY") {
        Ok(k) if !k.is_empty() => k,
        _ => {
            warn!("REWARDS_MINTER_PRIVKEY not set â batch reward job disabled");
            return;
        }
    };

    let mut ticker = interval(Duration::from_secs(3600)); // every hour

    loop {
        ticker.tick().await;
        info!("Running batch reward mint job...");

        if let Err(e) = run_batch(&state, &privkey).await {
            error!("Batch reward job failed: {e}");
        }
    }
}

#[derive(sqlx::FromRow)]
struct PayoutRow {
    id: uuid::Uuid,
    user_id: uuid::Uuid,
    wallet: Option<String>,
    action: Option<String>,
    amount: Option<f64>,
}

sol! {
    #[sol(rpc)]
    contract YeetToken {
        function batchMintRewards(address[] recipients, uint256[] amounts, string[] actions) external;
        function minter() external view returns (address);
        function mintingPaused() external view returns (bool);
        function dailyRemaining() external view returns (uint256);
    }
}

fn max_attempts() -> i32 {
    std::env::var("YEET_MINT_MAX_ATTEMPTS").ok().and_then(|s| s.parse().ok()).unwrap_or(5)
}

/// Rows per on-chain batch. Each recipient costs storage writes + calldata;
/// keeping batches small bounds gas and the blast radius of one bad row.
const BATCH_MAX: i64 = 100;

/// One validated payout row as it goes into `batchMintRewards`.
#[derive(Clone, Debug)]
struct MintRow {
    id: uuid::Uuid,
    to: Address,
    wei: U256,
    action: String,
}

/// Outcome of simulating a batch: rows that mint together (`good`, with the
/// estimated gas for exactly that set), rows that revert on their own
/// (`bad`, with the node's reason), rows the simulation budget did not reach
/// (`unresolved`), or an RPC failure that is not a revert (`rpc_error`).
struct Simulation {
    good: Vec<MintRow>,
    gas: u64,
    bad: Vec<(MintRow, String)>,
    unresolved: Vec<MintRow>,
    rpc_error: Option<String>,
}

/// Upper bound on `eth_estimateGas` calls per run. A batch of 100 with a
/// single bad row needs about 2·log2(100) ≈ 14 simulations; the budget
/// bounds the worst case (many bad rows) instead of hammering the RPC.
const MAX_SIMULATIONS: usize = 32;

fn is_revert(err: &str) -> bool {
    let e = err.to_ascii_lowercase();
    e.contains("revert") || e.contains("execution failed") || e.contains("invalid opcode")
}

/// Bisect the batch with `estimate_gas` so one reverting recipient no
/// longer blocks everyone else (audit M-M3). Iterative (a stack of
/// sub-batches) so the async fn needs no boxing.
async fn isolate_revertors<P: Provider>(contract: &YeetToken::YeetTokenInstance<P>, rows: Vec<MintRow>) -> Simulation {
    let mut out = Simulation { good: Vec::new(), gas: 0, bad: Vec::new(), unresolved: Vec::new(), rpc_error: None };
    let mut stack: Vec<Vec<MintRow>> = vec![rows];
    let mut budget = MAX_SIMULATIONS;
    while let Some(mut part) = stack.pop() {
        if part.is_empty() { continue; }
        if budget == 0 { out.unresolved.extend(part); continue; }
        budget -= 1;
        let call = contract.batchMintRewards(
            part.iter().map(|m| m.to).collect(),
            part.iter().map(|m| m.wei).collect(),
            part.iter().map(|m| m.action.clone()).collect(),
        );
        match call.estimate_gas().await {
            Ok(g) => {
                // First simulation and it passed: the whole batch mints as
                // is, and `g` is already the estimate for exactly that set.
                if stack.is_empty() && out.good.is_empty() && out.bad.is_empty() && out.unresolved.is_empty() {
                    out.gas = g;
                }
                out.good.extend(part);
            }
            Err(e) => {
                let text = e.to_string();
                if !is_revert(&text) {
                    out.rpc_error = Some(text.chars().take(300).collect());
                    return out;
                }
                if part.len() == 1 {
                    out.bad.push((part.pop().unwrap(), text.chars().take(300).collect()));
                } else {
                    let right = part.split_off(part.len() / 2);
                    stack.push(right);
                    stack.push(part);
                }
            }
        }
    }
    // Gas for the surviving set (a subset of the simulated parts may need
    // a different estimate than the parts did individually).
    if !out.good.is_empty() && out.gas == 0 {
        let call = contract.batchMintRewards(
            out.good.iter().map(|m| m.to).collect(),
            out.good.iter().map(|m| m.wei).collect(),
            out.good.iter().map(|m| m.action.clone()).collect(),
        );
        match call.estimate_gas().await {
            Ok(g) => out.gas = g,
            Err(e) => { out.rpc_error = Some(e.to_string().chars().take(300).collect()); }
        }
    }
    out
}

/// Settle a batch that we know the outcome of: `success` ⇒ minted (tx hash
/// as evidence + one ONCHAIN_PAYOUT journal entry per row); otherwise back to
/// `pending` (or `failed` once the attempt budget is spent). Only rows still
/// in `minting` are touched, so a concurrent admin action cannot be undone.
async fn finalize_batch(state: &AppState, ids: &[uuid::Uuid], tx_hash: &str, success: bool, why: &str) {
    if success {
        let rows: Vec<(uuid::Uuid, uuid::Uuid, Option<String>, f64)> = sqlx::query_as(
            "UPDATE token_rewards r SET tx_hash = $1, status = 'minted', pending_tx_hash = NULL
              WHERE r.id = ANY($2) AND r.status = 'minting'
              RETURNING r.id, r.user_id,
                        COALESCE(r.wallet_address, (SELECT u.wallet_address FROM users u WHERE u.id = r.user_id)),
                        r.amount::float8"
        ).bind(tx_hash).bind(ids).fetch_all(&state.db.pool).await.unwrap_or_default();
        info!("batch-rewards: {} rows minted in {tx_hash}", rows.len());
        // Ledger: best-effort after the on-chain settlement (a journal hiccup
        // must never make a mined mint look un-mined).
        for (payout_id, user_id, wallet, yeet) in rows {
            let _ = crate::services::ledger::record(&state.db.pool, crate::services::ledger::NewEntry {
                tx_type: crate::services::ledger::tx_type::ONCHAIN_PAYOUT.into(),
                asset: crate::services::ledger::asset::YEET.into(),
                amount: yeet,
                user_id: Some(user_id),
                user_wallet: wallet,
                reference_type: Some("payout".into()),
                reference_id: Some(payout_id.to_string()),
                onchain_tx_hash: Some(tx_hash.to_string()),
                description: Some("points→YEET conversion paid on-chain".into()),
                ..Default::default()
            }).await;
        }
    } else {
        let err_text: String = why.chars().take(500).collect();
        let res = sqlx::query(
            "UPDATE token_rewards
                SET last_error = $2, pending_tx_hash = NULL,
                    status = CASE WHEN mint_attempts >= $3 THEN 'failed' ELSE 'pending' END
              WHERE id = ANY($1) AND status = 'minting'"
        ).bind(ids).bind(&err_text).bind(max_attempts()).execute(&state.db.pool).await;
        match res {
            Ok(r) => warn!("batch-rewards: {} rows NOT minted ({err_text}); returned to the queue / parked", r.rows_affected()),
            Err(e) => error!("batch-rewards: could not record mint failure: {e}"),
        }
    }
}

/// Before minting anything new, settle batches whose receipt we lost
/// (crash / timeout after broadcast). A mined tx is finalised by its real
/// status; a tx that never mined after two hours goes back to the queue.
/// Rows stuck in `minting` without a broadcast hash for two hours are
/// released as well. This is what makes a retry safe: a row is only
/// re-minted once its previous attempt is known to have failed.
async fn reconcile_inflight<P: Provider>(state: &AppState, provider: &P) {
    let hashes: Vec<String> = sqlx::query_scalar(
        "SELECT DISTINCT pending_tx_hash FROM token_rewards WHERE status = 'minting' AND pending_tx_hash IS NOT NULL"
    ).fetch_all(&state.db.pool).await.unwrap_or_default();
    for h in hashes {
        let ids: Vec<uuid::Uuid> = sqlx::query_scalar(
            "SELECT id FROM token_rewards WHERE status = 'minting' AND pending_tx_hash = $1"
        ).bind(&h).fetch_all(&state.db.pool).await.unwrap_or_default();
        let Ok(hash) = h.parse::<B256>() else {
            finalize_batch(state, &ids, &h, false, "unparseable pending tx hash").await; continue;
        };
        match provider.get_transaction_receipt(hash).await {
            Ok(Some(receipt)) => {
                let ok = receipt.status();
                info!("batch-rewards: reconciled {} rows of {h} → {}", ids.len(), if ok { "minted" } else { "reverted" });
                finalize_batch(state, &ids, &h, ok, &format!("on-chain revert in {h}")).await;
            }
            Ok(None) => {
                let _ = sqlx::query(
                    "UPDATE token_rewards SET status = 'pending', pending_tx_hash = NULL,
                            last_error = 'broadcast tx not mined within 2h, re-queued'
                      WHERE status = 'minting' AND pending_tx_hash = $1 AND minting_started_at < NOW() - INTERVAL '2 hours'"
                ).bind(&h).execute(&state.db.pool).await;
            }
            Err(e) => warn!("batch-rewards: receipt lookup for {h} failed: {e} — will retry next run"),
        }
    }
    let _ = sqlx::query(
        "UPDATE token_rewards SET status = 'pending', last_error = 'minting state released (no broadcast recorded)'
          WHERE status = 'minting' AND pending_tx_hash IS NULL AND minting_started_at < NOW() - INTERVAL '2 hours'"
    ).execute(&state.db.pool).await;
}

async fn run_batch(state: &AppState, privkey: &str) -> Result<()> {
    // Set up signer. Chain id comes from env so the backend and the
    // frontend (window.YEET_CHAIN, via /api/v1/config) stay in lock-step;
    // default 97 (BSC Testnet) during the testnet phase (docs/mica/10); the
    // default RPC follows the chain id so the two can never disagree.
    let chain_id: u64 = std::env::var("YEET_CHAIN_ID")
        .ok().and_then(|s| s.parse().ok()).unwrap_or(97);
    let signer: PrivateKeySigner = privkey.parse::<PrivateKeySigner>()?
        .with_chain_id(Some(chain_id));
    let our_addr = signer.address();
    let default_rpc = if chain_id == 97 {
        "https://data-seed-prebsc-1-s1.binance.org:8545/"
    } else {
        "https://bsc-dataseed.binance.org/"
    };
    let rpc_url = std::env::var("BSC_RPC_URL").unwrap_or_else(|_| default_rpc.into());
    // Recommended fillers (nonce, chain id, gas) + the minter wallet.
    let provider = ProviderBuilder::new().wallet(signer).connect_http(rpc_url.parse()?);
    let token_addr: Address = std::env::var("YEET_TOKEN_ADDRESS")?.parse()?;
    let contract = YeetToken::new(token_addr, provider.clone());

    // 0. Settle anything left in flight by a previous run.
    reconcile_inflight(state, &provider).await;

    // 1. Only user-initiated POINT→YEET conversions are minted on-chain
    //    (docs/mica/05, one-way). The payout target is the wallet recorded
    //    at conversion time (fallback: the linked wallet, for rows created
    //    before the column existed).
    let rows: Vec<PayoutRow> = sqlx::query_as(
        "SELECT r.id, r.user_id, COALESCE(r.wallet_address, u.wallet_address) AS wallet,
                r.action::text AS action, r.amount::float8 AS amount
           FROM token_rewards r JOIN users u ON u.id = r.user_id
          WHERE r.tx_hash IS NULL AND r.kind = 'conversion' AND r.status = 'pending'
            AND COALESCE(r.wallet_address, u.wallet_address) IS NOT NULL
          ORDER BY r.created_at ASC LIMIT $1"
    ).bind(BATCH_MAX).fetch_all(&state.db.pool).await?;

    if rows.is_empty() {
        info!("No pending rewards to mint.");
        return Ok(());
    }
    info!("Minting {} reward records on chain {chain_id}...", rows.len());

    // 1b. Contract guards (docs/mica/10): the token mints only for its
    //     `minter`, never while paused, and at most `dailyMintCap` per UTC
    //     day. Check up front so a wrong key or a paused contract holds the
    //     queue (rows stay 'pending') instead of burning gas on reverts.
    match contract.minter().call().await {
        Ok(m) if m == our_addr => {}
        Ok(m) => {
            tracing::error!("batch-rewards: REWARDS_MINTER_PRIVKEY is {our_addr:?} but the token's minter is {m:?} — holding {} payouts (owner must call setMinter)", rows.len());
            return Ok(());
        }
        Err(e) => {
            warn!("batch-rewards: cannot read minter(): {e} — holding payouts until the next run");
            return Ok(());
        }
    }
    if contract.mintingPaused().call().await.unwrap_or(false) {
        warn!("batch-rewards: minting is paused on the token — holding {} payouts", rows.len());
        return Ok(());
    }
    // Daily cap: rows that do not fit today's remaining budget simply wait.
    let mut budget: U256 = contract.dailyRemaining().call().await.unwrap_or(U256::MAX);

    // 2. Build the call arrays in ONE pass so recipients/amounts/actions can
    //    never desync, and remember exactly which rows are in the tx.
    let mut mint_rows: Vec<MintRow> = Vec::with_capacity(rows.len());
    // F6 — sanctions screening (docs/mica/04 §B): a hit parks the row as
    // 'failed' with the reason (admin queue → reject/refund); no loaded list
    // holds the whole batch for the next run rather than paying out blind.
    let mut sanctioned_ids: Vec<uuid::Uuid> = Vec::new();
    let mut screening_unavailable = false;
    for r in &rows {
        let Some(wallet) = r.wallet.as_ref() else { continue; };
        match crate::services::sanctions::check(wallet) {
            crate::services::sanctions::Verdict::Clear => {}
            crate::services::sanctions::Verdict::Sanctioned => {
                warn!("batch-rewards: reward {} — payout address {wallet} is on the sanctions list, parking as failed", r.id);
                sanctioned_ids.push(r.id);
                continue;
            }
            crate::services::sanctions::Verdict::Unknown => { screening_unavailable = true; break; }
        }
        let addr = match wallet.parse::<Address>() {
            Ok(a) if a != Address::ZERO => a,
            Ok(_) => { warn!("batch-rewards: skip reward {} — zero address", r.id); continue; }
            Err(e) => { warn!("batch-rewards: skip reward {} — bad wallet {wallet}: {e}", r.id); continue; }
        };
        let yeet: f64 = r.amount.unwrap_or(0.0);
        if !yeet.is_finite() || yeet <= 0.0 {
            warn!("batch-rewards: skip reward {} — invalid amount {yeet}", r.id);
            continue;
        }
        let wei = (yeet * 1e18) as u128; // finite + positive, checked above
        let wei = U256::from(wei);
        if wei > budget {
            info!("batch-rewards: reward {} ({yeet} YEET) exceeds today's remaining mint cap — waits for the next UTC day", r.id);
            continue;
        }
        budget -= wei;
        mint_rows.push(MintRow { id: r.id, to: addr, wei, action: r.action.clone().unwrap_or_default() });
    }

    if screening_unavailable {
        warn!("batch-rewards: sanctions list not loaded yet — holding {} pending payouts until the next run", rows.len());
        return Ok(());
    }
    if !sanctioned_ids.is_empty() {
        sqlx::query(
            "UPDATE token_rewards
                SET status = 'failed',
                    last_error = 'SANCTIONED_ADDRESS: payout address is on the sanctions list (F6 screening)'
              WHERE id = ANY($1) AND status = 'pending'"
        )
        .bind(&sanctioned_ids)
        .execute(&state.db.pool).await?;
    }
    if mint_rows.is_empty() {
        info!("No mintable rewards after validation.");
        return Ok(());
    }
    let included_ids: Vec<uuid::Uuid> = mint_rows.iter().map(|m| m.id).collect();

    // 3. Claim the rows (pending → minting) BEFORE broadcasting, so a crash
    //    between send and receipt leaves a visible in-flight state instead
    //    of a silent second mint next hour (audit M-H1).
    let claimed = sqlx::query(
        "UPDATE token_rewards
            SET status = 'minting', mint_attempts = mint_attempts + 1,
                minting_started_at = NOW(), pending_tx_hash = NULL
          WHERE id = ANY($1) AND status = 'pending'"
    ).bind(&included_ids).execute(&state.db.pool).await?;
    if claimed.rows_affected() as usize != included_ids.len() {
        warn!("batch-rewards: claimed {} of {} rows (concurrent change) — releasing and retrying next run",
              claimed.rows_affected(), included_ids.len());
        finalize_batch(state, &included_ids, "", false, "batch claim mismatch").await;
        return Ok(());
    }

    // 4. Simulate, isolating bad rows. estimate_gas simulates the call: a
    //    revert means at least one row makes the whole batch revert. One
    //    bad recipient used to send the entire batch back to the queue
    //    (audit M-M3); now the revertors are bisected out and parked on
    //    their own while everyone else is minted. Gas is estimated rather
    //    than constant (a fixed 500k reverted on bigger batches, which the
    //    old code then recorded as a success — audit M-C2).
    let sim = isolate_revertors(&contract, mint_rows).await;
    if let Some(err) = sim.rpc_error {
        // Not a revert but an RPC problem: nothing was learned, release
        // every row and try again next run (as before).
        finalize_batch(state, &included_ids, "", false, &format!("gas estimation failed: {err}")).await;
        return Err(anyhow::anyhow!("gas estimation failed: {err}"));
    }
    for (row, why) in &sim.bad {
        warn!("batch-rewards: reward {} ({:?}) reverts on its own — parked: {why}", row.id, row.to);
        finalize_batch(state, &[row.id], "", false, &format!("simulation reverted for this payout: {why}")).await;
    }
    if !sim.unresolved.is_empty() {
        let ids: Vec<uuid::Uuid> = sim.unresolved.iter().map(|r| r.id).collect();
        warn!("batch-rewards: {} rows left unresolved by bisection (simulation budget spent) — retry next run", ids.len());
        finalize_batch(state, &ids, "", false, "bisection budget exhausted; retried next run").await;
    }
    if sim.good.is_empty() {
        return Err(anyhow::anyhow!("batch mint: every row reverted in simulation"));
    }
    let included_ids: Vec<uuid::Uuid> = sim.good.iter().map(|m| m.id).collect();
    let n = sim.good.len() as u64;
    let gas = (sim.gas * 12 / 10).max(150_000 + 90_000 * n);
    // BSC: legacy (pre-EIP-1559) pricing — setting gas_price keeps the
    // gas filler from building a type-2 transaction.
    let gas_price = provider.get_gas_price().await?;
    let call = contract.batchMintRewards(
        sim.good.iter().map(|m| m.to).collect(),
        sim.good.iter().map(|m| m.wei).collect(),
        sim.good.iter().map(|m| m.action.clone()).collect(),
    ).gas(gas).gas_price(gas_price);
    let pending = match call.send().await {
        Ok(p) => p,
        Err(e) => {
            // Nothing was accepted by the node (or we cannot tell): release
            // the rows; if the node did accept it, the next run's receipt
            // lookup cannot find a hash for them — hence the 2h release
            // window in reconcile_inflight rather than an instant retry.
            let _ = sqlx::query(
                "UPDATE token_rewards SET last_error = $2 WHERE id = ANY($1) AND status = 'minting'"
            ).bind(&included_ids).bind(format!("broadcast failed: {e}").chars().take(500).collect::<String>())
             .execute(&state.db.pool).await;
            return Err(e.into());
        }
    };
    let tx_hash = format!("{:?}", pending.tx_hash());
    let pending = pending.with_timeout(Some(Duration::from_secs(240)));
    info!("Batch mint tx broadcast: {tx_hash} ({n} recipients, gas {gas})");
    let _ = sqlx::query(
        "UPDATE token_rewards SET pending_tx_hash = $1 WHERE id = ANY($2) AND status = 'minting'"
    ).bind(&tx_hash).bind(&included_ids).execute(&state.db.pool).await;

    // 5. Wait for the receipt and settle by its real status.
    match pending.get_receipt().await {
        Ok(receipt) => {
            let ok = receipt.status();
            finalize_batch(state, &included_ids, &tx_hash, ok, &format!("on-chain revert in {tx_hash}")).await;
            if !ok { return Err(anyhow::anyhow!("batch mint reverted: {tx_hash}")); }
        }
        Err(e) => warn!("batch-rewards: waiting for receipt of {tx_hash} failed ({e}); rows stay in 'minting' until reconciled"),
    }
    Ok(())
}

/// Also runs a cleanup job to soft-delete expired non-NFT posts
pub async fn start_cleanup_job(state: AppState) {
    let mut ticker = interval(Duration::from_secs(300)); // every 5 minutes
    let uploads_root = std::env::var("UPLOADS_DIR").unwrap_or_else(|_| "/app/uploads".into());
    loop {
        ticker.tick().await;
        match sqlx::query_scalar!(
            r#"SELECT cleanup_expired_posts() as "count!""#
        )
        .fetch_one(&state.db.pool)
        .await
        {
            Ok(n) if n > 0 => info!("Cleaned up {} expired posts.", n),
            Ok(_) => {}
            Err(e) => error!("Cleanup job error: {e}"),
        }

        // Orphan-sweep posts-media/. Any file in that dir whose URL is
        // no longer referenced from posts.media_url is removed — that
        // covers both posts deleted by `cleanup_expired_posts` above
        // and uploads where the user never hit "YEET IT".
        // Guard: only touch files older than ~30 min to avoid racing
        // an in-progress upload (multipart save → INSERT into posts).
        sweep_post_media_orphans(&state, &uploads_root).await;
    }
}

async fn sweep_post_media_orphans(state: &AppState, uploads_root: &str) {
    let dir = std::path::Path::new(uploads_root).join("posts-media");
    let mut rd = match tokio::fs::read_dir(&dir).await {
        Ok(rd) => rd,
        // posts-media/ is created lazily on first upload — missing is fine.
        Err(_) => return,
    };

    let referenced: std::collections::HashSet<String> = match sqlx::query_scalar::<_, String>(
        "SELECT media_url FROM posts
          WHERE media_url LIKE '/uploads/posts-media/%'"
    ).fetch_all(&state.db.pool).await {
        Ok(v) => v.into_iter().collect(),
        Err(e) => { warn!("posts-media sweep: DB scan error: {e}"); return; }
    };

    let cutoff = std::time::SystemTime::now() - Duration::from_secs(30 * 60);
    let mut removed: u64 = 0;
    while let Ok(Some(entry)) = rd.next_entry().await {
        let path = entry.path();
        let fname = match path.file_name().and_then(|s| s.to_str()) {
            Some(n) => n.to_string(),
            None => continue,
        };
        let url = format!("/uploads/posts-media/{fname}");
        if referenced.contains(&url) { continue; }
        // Skip very-recent files — they may belong to a post-in-flight.
        if let Ok(meta) = entry.metadata().await {
            if let Ok(modified) = meta.modified() {
                if modified > cutoff { continue; }
            }
        }
        if let Err(e) = tokio::fs::remove_file(&path).await {
            warn!("Failed to remove orphan post-media {}: {e}", path.display());
        } else {
            removed += 1;
        }
    }
    if removed > 0 {
        info!("posts-media sweep: removed {removed} orphan files.");
    }
}

/// Hard-cap retention for encrypted messages: anything past
/// `expires_at` (server-set to created_at + 30 days) is purged from
/// the database. Runs hourly. Per-user retention shorter than 30 d
/// is enforced client-side as a display filter on top of this.
///
/// For image messages we collect the on-disk blob paths first and
/// unlink them after the DB rows are gone — otherwise we'd leak
/// orphaned ciphertext blobs into UPLOADS_DIR/dm-blobs/.
pub async fn start_message_cleanup_job(state: AppState) {
    let mut ticker = interval(Duration::from_secs(3600));
    let uploads_root = std::env::var("UPLOADS_DIR").unwrap_or_else(|_| "/app/uploads".into());
    loop {
        ticker.tick().await;

        // 0. Per-user retention (audit MSG-M8): a member's 1/7/30-day
        //    setting hides messages older than that for THAT member only;
        //    once every member has hidden a message (by retention or
        //    "delete for me") the row is purged. Blobs are unlinked below
        //    together with the expired ones.
        if let Err(e) = sqlx::query(
            "INSERT INTO message_hides (message_id, user_id)
             SELECT m.id, cm.user_id
               FROM messages m
               JOIN conversation_members cm ON cm.conversation_id = m.conversation_id
               JOIN users u ON u.id = cm.user_id
              WHERE m.created_at < NOW() - make_interval(days => u.dm_retention_days::int)
             ON CONFLICT DO NOTHING"
        ).execute(&state.db.pool).await {
            error!("Retention-hide error: {e}");
        }
        let all_hidden = "NOT EXISTS (SELECT 1 FROM conversation_members cm
                                       WHERE cm.conversation_id = m.conversation_id
                                         AND NOT EXISTS (SELECT 1 FROM message_hides h
                                                          WHERE h.message_id = m.id AND h.user_id = cm.user_id))
                          AND EXISTS (SELECT 1 FROM conversation_members cm2 WHERE cm2.conversation_id = m.conversation_id)";
        // Dynamic SQL audited for sqlx 0.9 (`SqlSafeStr`): only constant fragments or
        // whitelisted identifiers are interpolated; every user-supplied value is bound.
        let hidden_paths: Vec<String> = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
            "SELECT m.blob_path FROM messages m WHERE m.blob_path IS NOT NULL AND {all_hidden}"
        ))).fetch_all(&state.db.pool).await.unwrap_or_default();
        match sqlx::query(sqlx::AssertSqlSafe(format!("DELETE FROM messages m WHERE {all_hidden}"))).execute(&state.db.pool).await {
            Ok(r) if r.rows_affected() > 0 => info!("Message cleanup: purged {} messages hidden by every member.", r.rows_affected()),
            Ok(_) => {}
            Err(e) => error!("Hidden-message purge error: {e}"),
        }

        // 1. Snapshot expired image blob paths before deleting rows.
        let mut expired_paths: Vec<String> = match sqlx::query_scalar(
            "SELECT blob_path FROM messages
              WHERE expires_at < NOW() AND blob_path IS NOT NULL"
        ).fetch_all(&state.db.pool).await {
            Ok(v) => v,
            Err(e) => { error!("Expired-blob scan error: {e}"); Vec::new() }
        };
        expired_paths.extend(hidden_paths);

        match sqlx::query("DELETE FROM messages WHERE expires_at < NOW()")
            .execute(&state.db.pool).await
        {
            Ok(r) if r.rows_affected() > 0 => {
                info!("Message cleanup: purged {} expired messages.", r.rows_affected())
            }
            Ok(_) => {}
            Err(e) => error!("Message cleanup error: {e}"),
        }

        // 2. Unlink blobs whose rows just vanished.
        for rel in expired_paths {
            if rel.contains("..") { continue; } // defensive: never escape
            let full = std::path::Path::new(&uploads_root).join(&rel);
            if let Err(e) = tokio::fs::remove_file(&full).await {
                warn!("Failed to remove orphaned blob {}: {e}", full.display());
            }
        }

        // 3. Old pending invitations.
        if let Err(e) = sqlx::query(
            "DELETE FROM group_invitations
              WHERE status = 'pending'
                AND created_at < NOW() - INTERVAL '30 days'"
        ).execute(&state.db.pool).await {
            warn!("Old-invitations purge error: {e}");
        }

        // 4. Scrub disclosed_plaintext from resolved message reports
        //    older than 90 days. Metadata stays for abuse-pattern
        //    analysis; the content is purged so a future DB leak
        //    can't expose old DMs that someone reported.
        if let Err(e) = sqlx::query(
            "UPDATE message_reports
                SET disclosed_plaintext = NULL
              WHERE status <> 'pending'
                AND resolved_at IS NOT NULL
                AND resolved_at < NOW() - INTERVAL '90 days'
                AND disclosed_plaintext IS NOT NULL"
        ).execute(&state.db.pool).await {
            warn!("Report plaintext scrub error: {e}");
        }

        // 5. Hard-delete fully-revoked sessions older than the
        //    refresh-token lifetime. Active and rotated rows stay so
        //    reuse detection keeps its history during the refresh
        //    window; only rows that already lost their grace period
        //    get cleaned.
        if let Err(e) = sqlx::query(
            "DELETE FROM user_sessions
              WHERE revoked_at IS NOT NULL
                AND revoked_at < NOW() - INTERVAL '30 days'"
        ).execute(&state.db.pool).await {
            warn!("Session GC error: {e}");
        }

        // 7. Purge age-verification PII blobs past their grace window.
        //    Decided cases keep their metadata (for the audit trail)
        //    but their on-disk biometric + ID blobs are scrubbed:
        //      * approved → 7-day grace (decision is settled fast)
        //      * rejected → 30-day grace (user appeal window)
        //      * withdrawn → already purged at withdraw time
        //    Once the blob files are gone, blobs_purged_at is set and
        //    the paths are nulled so a re-run is a no-op.
        let due: Vec<(uuid::Uuid, Option<String>, Option<String>, String)> = sqlx::query_as(
            "SELECT id, face_scan_path, id_document_path, status
               FROM age_verification_cases
              WHERE blobs_purged_at IS NULL
                AND reviewed_at IS NOT NULL
                AND ((status = 'approved' AND reviewed_at < NOW() - INTERVAL '7 days')
                  OR (status = 'rejected' AND reviewed_at < NOW() - INTERVAL '30 days'))
              LIMIT 200"
        ).fetch_all(&state.db.pool).await.unwrap_or_default();
        for (cid, fp, ip, _st) in due {
            if let Some(p) = &fp { let _ = crate::services::pii_vault::purge_blob(p).await; }
            if let Some(p) = &ip { let _ = crate::services::pii_vault::purge_blob(p).await; }
            if let Err(e) = sqlx::query(
                "UPDATE age_verification_cases
                    SET face_scan_path = NULL,
                        id_document_path = NULL,
                        ai_adult_prob = NULL, ai_child_prob = NULL, ai_face_score = NULL,
                        blobs_purged_at = NOW()
                  WHERE id = $1"
            ).bind(cid).execute(&state.db.pool).await {
                warn!("Age-verify blob purge update error: {e}");
            }
        }

        // 8. Prune stale E2EE devices. A device's last_seen_at is
        //    bumped on every prekey provision/replenish (i.e. whenever
        //    the user opens messaging on it). A device untouched for
        //    90 days is treated as gone: drop its prekeys and the
        //    device row so senders stop wasting a multi-device fan-out
        //    slot encrypting to a browser that will never read it.
        //    The prekeys are keyed by (user_id, device_id) (no FK to
        //    user_devices), so delete both explicitly.
        let stale: Vec<(uuid::Uuid, String)> = sqlx::query_as(
            "SELECT user_id, device_id FROM user_devices
              WHERE last_seen_at < NOW() - INTERVAL '90 days'"
        ).fetch_all(&state.db.pool).await.unwrap_or_default();
        for (uid, dev) in stale {
            let _ = sqlx::query("DELETE FROM one_time_prekeys WHERE user_id = $1 AND device_id = $2")
                .bind(uid).bind(&dev).execute(&state.db.pool).await;
            let _ = sqlx::query("DELETE FROM signed_prekeys WHERE user_id = $1 AND device_id = $2")
                .bind(uid).bind(&dev).execute(&state.db.pool).await;
            if let Err(e) = sqlx::query("DELETE FROM user_devices WHERE user_id = $1 AND device_id = $2")
                .bind(uid).bind(&dev).execute(&state.db.pool).await {
                warn!("Stale-device prune error: {e}");
            }
        }
    }
}

/// Materialise due rows from `scheduled_posts` into `posts`. Runs once
/// a minute — fine for "schedule for 14:32" granularity. The INSERT
/// uses the scheduled row's own `publish_at` as the base for
/// `expires_at`, so a post scheduled for next Tuesday at 9am vanishes
/// next Wednesday at 9am, not 24h after the row was created. Permanent
/// posts get the 100-year horizon used elsewhere.
pub async fn start_scheduled_publish_job(state: AppState) {
    let mut ticker = interval(Duration::from_secs(60));
    loop {
        ticker.tick().await;
        // Two-step: select + delete + insert, all in one tx so we don't
        // double-publish if the worker crashes mid-loop and restarts.
        let mut tx = match state.db.pool.begin().await {
            Ok(t) => t,
            Err(e) => { error!("scheduled-publish: begin tx: {e}"); continue; }
        };

        let due: Vec<DueScheduledPost> = match sqlx::query_as(
            "SELECT id, author_id, content, media_url, is_adult, is_nft,
                    nft_price_yeet::float8 AS nft_price_yeet,
                    is_permanent,
                    ppv_price_yeet::float8 AS ppv_price_yeet,
                    publish_at
               FROM scheduled_posts sp
              WHERE publish_at <= NOW()
                AND NOT EXISTS (SELECT 1 FROM users bu WHERE bu.id = sp.author_id
                                   AND bu.posting_banned_until IS NOT NULL AND bu.posting_banned_until > NOW())
              ORDER BY publish_at ASC
              LIMIT 500
              FOR UPDATE SKIP LOCKED"
        ).fetch_all(&mut *tx).await {
            Ok(v) => v,
            Err(e) => { error!("scheduled-publish: select: {e}"); let _ = tx.rollback().await; continue; }
        };

        if due.is_empty() {
            let _ = tx.rollback().await;
            continue;
        }

        let mut published = 0u64;
        for row in &due {
            let expires_at = if row.is_permanent || row.is_nft {
                row.publish_at + chrono::Duration::hours(24 * 365 * 100)
            } else {
                row.publish_at + chrono::Duration::hours(24)
            };
            let media_arr: Vec<String> = row.media_url.iter().cloned().collect();
            let insert = sqlx::query(
                "INSERT INTO posts
                   (author_id, content, media_urls, media_url, expires_at, is_adult,
                    is_nft, nft_price_yeet, is_permanent, ppv_price_yeet, created_at)
                 VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11)"
            )
            .bind(row.author_id).bind(&row.content).bind(&media_arr)
            .bind(row.media_url.as_deref())
            .bind(expires_at)
            .bind(row.is_adult).bind(row.is_nft).bind(row.nft_price_yeet)
            // Store computed permanence (matches expires_at above) so an NFT
            // scheduled post materialises into the permanent list, not just
            // the 24h feed.
            .bind(row.is_permanent || row.is_nft).bind(row.ppv_price_yeet)
            .bind(row.publish_at)
            .execute(&mut *tx).await;
            if let Err(e) = insert {
                warn!("scheduled-publish: insert post {}: {e}", row.id);
                continue;
            }
            if let Err(e) = sqlx::query("DELETE FROM scheduled_posts WHERE id = $1")
                .bind(row.id).execute(&mut *tx).await
            {
                warn!("scheduled-publish: delete sched {}: {e}", row.id);
                continue;
            }
            published += 1;
        }

        if let Err(e) = tx.commit().await {
            error!("scheduled-publish: commit: {e}");
        } else if published > 0 {
            info!("Scheduled-publish: materialised {published} posts.");
        }
    }
}

/// Janitor for `lives`. Closes broadcasts that the host never properly
/// ended (status='live' with no events for 6h — probably a client
/// crash) and marks scheduled lives that were never started as
/// 'cancelled' once they're 2h past their start slot. Also prunes
/// fully-ended lives older than 30 days so the table doesn't grow
/// unbounded.
pub async fn start_lives_sweep_job(state: AppState) {
    let mut ticker = interval(Duration::from_secs(600)); // 10 min
    loop {
        ticker.tick().await;

        if let Err(e) = sqlx::query(
            "UPDATE lives
                SET status = 'ended', ended_at = NOW()
              WHERE status = 'live'
                AND started_at < NOW() - INTERVAL '6 hours'"
        ).execute(&state.db.pool).await {
            warn!("lives sweep (stuck-live): {e}");
        }
        // Remove the segment files of lives that are over.
        if let Ok(ids) = sqlx::query_scalar::<_, uuid::Uuid>(
            "SELECT l.id FROM lives l
              WHERE l.status IN ('ended','cancelled') AND l.stream_key IS NOT NULL
                AND EXISTS (SELECT 1 FROM live_segments s WHERE s.live_id = l.id)"
        ).fetch_all(&state.db.pool).await {
            for id in ids { crate::api::live_media::cleanup(&state.db.pool, id).await; }
        }

        // Cancelling expired-scheduled lives also needs to refund any
        // promo the host pre-paid for. Do both in one tx so we never
        // leak YEET if the second statement fails mid-flight.
        match state.db.pool.begin().await {
            Ok(mut tx) => {
                let scan = sqlx::query_scalar::<_, uuid::Uuid>(
                    "SELECT id FROM lives
                      WHERE status = 'scheduled'
                        AND scheduled_for IS NOT NULL
                        AND scheduled_for < NOW() - INTERVAL '2 hours'
                      FOR UPDATE"
                ).fetch_all(&mut *tx).await;
                let expired_ids: Vec<uuid::Uuid> = match scan {
                    Ok(v) => v,
                    Err(e) => {
                        warn!("lives sweep (expired-scheduled scan): {e}");
                        let _ = tx.rollback().await;
                        continue;
                    }
                };
                for live_id in &expired_ids {
                    if let Err(e) = sqlx::query("UPDATE lives SET status = 'cancelled' WHERE id = $1")
                        .bind(live_id).execute(&mut *tx).await {
                        warn!("lives sweep (cancel {live_id}): {e}");
                        continue;
                    }
                    // Same refund as cancel_live (balance, fee_ledger, journal entry).
                    if let Err(e) = crate::api::lives::refund_promotion_in_tx(&mut tx, *live_id).await {
                        warn!("lives sweep (refund promo of {live_id}): {e}");
                    }
                }
                if let Err(e) = tx.commit().await {
                    warn!("lives sweep (expired-scheduled commit): {e}");
                }
            }
            Err(e) => warn!("lives sweep (expired-scheduled tx): {e}"),
        }

        if let Err(e) = sqlx::query(
            "DELETE FROM lives
              WHERE status IN ('ended','cancelled')
                AND COALESCE(ended_at, created_at) < NOW() - INTERVAL '30 days'"
        ).execute(&state.db.pool).await {
            warn!("lives sweep (old-rows): {e}");
        }
    }
}

#[cfg(test)]
mod bisect_tests {
    use super::*;
    use alloy::providers::mock::Asserter;

    enum Resp { Ok(u64), Fail(&'static str) }

    fn row(i: u8) -> MintRow {
        MintRow { id: uuid::Uuid::from_u128(i as u128), to: Address::with_last_byte(i + 1), wei: U256::from(1u64), action: "conversion".into() }
    }
    fn revert() -> Resp { Resp::Fail("execution reverted: bad recipient") }
    fn ok(gas: u64) -> Resp { Resp::Ok(gas) }

    /// Mocked provider: responses are served in the listed order (FIFO).
    fn contract(responses: Vec<Resp>) -> YeetToken::YeetTokenInstance<impl Provider + Clone> {
        let asserter = Asserter::new();
        for r in responses {
            match r {
                Resp::Ok(g) => asserter.push_success(&U256::from(g)),
                Resp::Fail(m) => asserter.push_failure_msg(m),
            }
        }
        let provider = ProviderBuilder::new().connect_mocked_client(asserter);
        YeetToken::new(Address::ZERO, provider)
    }

    #[tokio::test]
    async fn one_bad_row_is_isolated_and_the_rest_mint() {
        // rows [0,1,2,3], row 2 reverts.
        // sequence: [0..4] Err → [0,1] Ok → [2,3] Err → [2] Err → [3] Ok → final gas for [0,1,3]
        let c = contract(vec![revert(), ok(100), revert(), revert(), ok(50), ok(300_000)]);
        let sim = isolate_revertors(&c, vec![row(0), row(1), row(2), row(3)]).await;
        assert!(sim.rpc_error.is_none());
        let good: Vec<u8> = sim.good.iter().map(|r| r.id.as_u128() as u8).collect();
        assert_eq!(good, vec![0, 1, 3]);
        assert_eq!(sim.bad.len(), 1);
        assert_eq!(sim.bad[0].0.id.as_u128(), 2);
        assert!(sim.bad[0].1.contains("reverted"));
        assert!(sim.unresolved.is_empty());
        assert_eq!(sim.gas, 300_000);
    }

    #[tokio::test]
    async fn clean_batch_needs_one_simulation() {
        let c = contract(vec![ok(777)]);
        let sim = isolate_revertors(&c, vec![row(0), row(1)]).await;
        assert_eq!(sim.good.len(), 2);
        assert!(sim.bad.is_empty());
        assert_eq!(sim.gas, 777);
    }

    #[tokio::test]
    async fn rpc_failure_is_not_treated_as_a_revert() {
        let c = contract(vec![Resp::Fail("connection refused")]);
        let sim = isolate_revertors(&c, vec![row(0), row(1)]).await;
        assert!(sim.rpc_error.is_some());
        assert!(sim.good.is_empty() && sim.bad.is_empty());
    }

    #[test]
    fn revert_classifier() {
        assert!(is_revert("execution reverted: YeetToken: cap"));
        assert!(!is_revert("error sending request for url"));
    }
}
