//! Feed handlers  global + following feed.
use axum::{extract::{Path, Query, State}, Json};
use serde::Deserialize;
use chrono::{DateTime, Utc};
use uuid::Uuid;
use crate::{AppError, AppResult, AppState, models::{FeedPost, FeedPostAuthor, PagedResponse}};
use crate::api::middleware::AuthUser;

#[derive(Debug, Deserialize)]
pub struct FeedQuery {
    pub page: Option<i64>,
    pub per_page: Option<i64>,
    pub adult: Option<bool>,
    /// Restrict the global feed to one post kind (`audio` = Audio Stories tab).
    pub kind: Option<String>,
    /// NFT tab: only NFT posts, regardless of age (they are permanent).
    pub nft: Option<bool>,
}

#[derive(sqlx::FromRow)]
struct FeedRow {
    id: Uuid,
    content: String,
    media_urls: Option<Vec<String>>,
    media_url: Option<String>,
    is_nft: bool,
    nft_token_id: Option<String>,
    nft_price_yeet: Option<f64>,
    is_permanent: Option<bool>,
    ppv_price_yeet: Option<f64>,
    like_count: i64,
    reshare_count: i64,
    comment_count: i64,
    expires_at: DateTime<Utc>,
    created_at: DateTime<Utc>,
    author_id: Uuid,
    wallet_address: Option<String>,
    display_name: Option<String>,
    avatar_url: Option<String>,
    tip_total_yeet: Option<f64>,
    #[sqlx(default)]
    is_unlocked: Option<bool>,
    #[sqlx(default)]
    reposted_from: Option<Uuid>,
    #[sqlx(default)]
    reposted_from_author_name: Option<String>,
    #[sqlx(default)]
    reposted_from_author_username: Option<String>,
    #[sqlx(default)]
    promoted_live_id: Option<Uuid>,
    #[sqlx(default)]
    pinned_until: Option<DateTime<Utc>>,
    #[sqlx(default)]
    lang: Option<String>,
    #[sqlx(default)]
    kind: Option<String>,
    #[sqlx(default)]
    author_is_bot: Option<bool>,
    automation_kind: Option<String>,
    #[sqlx(default)]
    is_adult: Option<bool>,
    #[sqlx(default)]
    author_username: Option<String>,
    /// Reposts go through POST /posts/:id/repost, which counts in
    /// `repost_count` (not `reshare_count`).
    #[sqlx(default)]
    repost_count: Option<i32>,
    #[sqlx(default)]
    visibility: Option<String>,
    #[sqlx(default)]
    is_liked: Option<bool>,
}

pub async fn get_feed(
    State(state): State<AppState>,
    auth: AuthUser,
    Query(q): Query<FeedQuery>,
) -> AppResult<Json<PagedResponse<FeedPost>>> {
    let page = q.page.unwrap_or(1).max(1);
    let per_page = q.per_page.unwrap_or(20).clamp(1, 50);
    let offset = (page - 1) * per_page;
    let viewer_id = resolve_viewer_id(&state, &auth).await?;
    let kind: Option<String> = match q.kind.as_deref().map(|k| k.trim()) {
        Some("audio") => Some("audio".into()),
        Some("text") => Some("text".into()),
        _ => None,
    };
    let (f_langs, f_countries) = viewer_filters(&state, viewer_id).await;
    let nft_only = q.nft.unwrap_or(false);

    // Permanent posts stay in the global feed for 24 h, then live on the
    // author's profile only — except posts by bot accounts (the changelog
    // bot's release notes), which stay in the feed for good and are not
    // subject to the viewer's language/country filter: they are the
    // platform's own announcements, not user content.
    let rows = sqlx::query_as::<_, FeedRow>(
        "SELECT p.id, p.content, p.media_urls, p.is_nft, p.nft_token_id,
            p.like_count, p.reshare_count, p.comment_count,
            p.expires_at, p.created_at,
            u.id as author_id, u.wallet_address, u.display_name, u.avatar_url,
            u.username AS author_username, p.repost_count, COALESCE(p.visibility::text, 'public') AS visibility, p.is_adult AS is_adult,
            COALESCE(p.tip_total_yeet, 0.0) as tip_total_yeet,
            p.media_url, CAST(p.nft_price_yeet AS DOUBLE PRECISION), p.is_permanent, CAST(p.ppv_price_yeet AS DOUBLE PRECISION),
            p.reposted_from,
            (SELECT COALESCE(ou.display_name, ou.username) FROM users ou WHERE ou.id = (SELECT op.author_id FROM posts op WHERE op.id = p.reposted_from)) AS reposted_from_author_name,
            (SELECT ou.username FROM users ou WHERE ou.id = (SELECT op.author_id FROM posts op WHERE op.id = p.reposted_from)) AS reposted_from_author_username,
            p.promoted_live_id, p.pinned_until, p.lang, p.kind, u.is_bot AS author_is_bot, p.automation_kind,
            (p.ppv_price_yeet IS NULL OR p.ppv_price_yeet = 0 OR p.author_id = $3
              OR EXISTS(SELECT 1 FROM ppv_unlocks pu WHERE pu.user_id = $3 AND pu.post_id = p.id)) AS is_unlocked,
            EXISTS(SELECT 1 FROM post_likes pl WHERE pl.post_id = p.id AND pl.user_id = $3) AS is_liked
        FROM posts p JOIN users u ON p.author_id = u.id
        WHERE p.expires_at > NOW() AND p.is_removed = FALSE AND p.deleted_at IS NULL AND p.is_adult = FALSE
          AND (p.is_permanent = FALSE OR p.created_at > NOW() - INTERVAL '24 hours' OR $4::text IS NOT NULL OR $7::bool OR u.is_bot)
          AND ($4::text IS NULL OR p.kind = $4)
          AND ($7::bool = FALSE OR p.is_nft = TRUE)
          AND (u.is_bot OR cardinality($5::text[]) = 0 OR p.lang = ANY($5) OR p.lang IS NULL OR p.lang = 'und')
          AND (u.is_bot OR cardinality($6::text[]) = 0 OR u.country_code = ANY($6))
          AND NOT EXISTS (SELECT 1 FROM user_blocks ub
                           WHERE (ub.blocker_id = $3 AND ub.blocked_id = u.id)
                              OR (ub.blocker_id = u.id AND ub.blocked_id = $3))
        ORDER BY (p.pinned_until IS NOT NULL AND p.pinned_until > NOW()) DESC,
                 p.pinned_until DESC NULLS LAST,
                 p.created_at DESC
        LIMIT $1 OFFSET $2"
    )
    .bind(per_page).bind(offset).bind(viewer_id).bind(&kind).bind(&f_langs).bind(&f_countries).bind(nft_only)
    .fetch_all(state.db.pool()).await.map_err(AppError::Database)?;

    let total: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM posts p JOIN users u ON p.author_id = u.id
          WHERE p.expires_at > NOW() AND p.deleted_at IS NULL AND p.is_adult = FALSE AND p.is_removed = FALSE
            AND (p.is_permanent = FALSE OR p.created_at > NOW() - INTERVAL '24 hours' OR $2::text IS NOT NULL OR $5::bool OR u.is_bot)
            AND ($2::text IS NULL OR p.kind = $2)
            AND ($5::bool = FALSE OR p.is_nft = TRUE)
            AND (u.is_bot OR cardinality($3::text[]) = 0 OR p.lang = ANY($3) OR p.lang IS NULL OR p.lang = 'und')
            AND (u.is_bot OR cardinality($4::text[]) = 0 OR u.country_code = ANY($4))
            AND NOT EXISTS (SELECT 1 FROM user_blocks ub
                             WHERE (ub.blocker_id = $1 AND ub.blocked_id = u.id)
                                OR (ub.blocker_id = u.id AND ub.blocked_id = $1))"
    )
    .bind(viewer_id).bind(&kind).bind(&f_langs).bind(&f_countries).bind(nft_only)
    .fetch_one(state.db.pool()).await.map_err(AppError::Database)?;

    let posts = rows.into_iter().map(row_to_feed_post).collect();
    Ok(Json(PagedResponse { success: true, data: posts, total, page, per_page }))
}

/// GET /api/v1/feed/permanent — every permanent post the viewer may see,
/// newest first: public ones from anybody (incl. the changelog bot's release
/// notes), followers-only ones from accounts the viewer follows, and the
/// viewer's own. Unlike the global feed there is no 24-hour cutoff; this is
/// the platform's permanent archive and backs the "Permanent Posts" view.
/// Honors block lists and the viewer's language/country filter (bots exempt).
pub async fn get_permanent_feed(
    State(state): State<AppState>,
    auth: AuthUser,
    Query(q): Query<FeedQuery>,
) -> AppResult<Json<PagedResponse<FeedPost>>> {
    let page = q.page.unwrap_or(1).max(1);
    let per_page = q.per_page.unwrap_or(20).clamp(1, 50);
    let offset = (page - 1) * per_page;
    let viewer_id = resolve_viewer_id(&state, &auth).await?;
    let (f_langs, f_countries) = viewer_filters(&state, viewer_id).await;

    let rows = sqlx::query_as::<_, FeedRow>(
        "SELECT p.id, p.content, p.media_urls, p.is_nft, p.nft_token_id,
            p.like_count, p.reshare_count, p.comment_count,
            p.expires_at, p.created_at,
            u.id as author_id, u.wallet_address, u.display_name, u.avatar_url,
            u.username AS author_username, p.repost_count, COALESCE(p.visibility::text, 'public') AS visibility, p.is_adult AS is_adult,
            COALESCE(p.tip_total_yeet, 0.0) as tip_total_yeet,
            p.media_url, CAST(p.nft_price_yeet AS DOUBLE PRECISION), p.is_permanent, CAST(p.ppv_price_yeet AS DOUBLE PRECISION),
            p.reposted_from,
            (SELECT COALESCE(ou.display_name, ou.username) FROM users ou WHERE ou.id = (SELECT op.author_id FROM posts op WHERE op.id = p.reposted_from)) AS reposted_from_author_name,
            (SELECT ou.username FROM users ou WHERE ou.id = (SELECT op.author_id FROM posts op WHERE op.id = p.reposted_from)) AS reposted_from_author_username,
            p.promoted_live_id, p.pinned_until, p.lang, p.kind, u.is_bot AS author_is_bot, p.automation_kind,
            (p.ppv_price_yeet IS NULL OR p.ppv_price_yeet = 0 OR p.author_id = $3
              OR EXISTS(SELECT 1 FROM ppv_unlocks pu WHERE pu.user_id = $3 AND pu.post_id = p.id)) AS is_unlocked,
            EXISTS(SELECT 1 FROM post_likes pl WHERE pl.post_id = p.id AND pl.user_id = $3) AS is_liked
        FROM posts p JOIN users u ON p.author_id = u.id
        WHERE p.is_permanent = TRUE AND p.is_removed = FALSE AND p.deleted_at IS NULL AND p.is_adult = FALSE
          AND (COALESCE(p.visibility::text, 'public') = 'public' OR p.author_id = $3
               OR EXISTS (SELECT 1 FROM follows f WHERE f.follower_id = $3 AND f.following_id = p.author_id))
          AND (u.is_bot OR cardinality($4::text[]) = 0 OR p.lang = ANY($4) OR p.lang IS NULL OR p.lang = 'und')
          AND (u.is_bot OR cardinality($5::text[]) = 0 OR u.country_code = ANY($5))
          AND NOT EXISTS (SELECT 1 FROM user_blocks ub
                           WHERE (ub.blocker_id = $3 AND ub.blocked_id = u.id)
                              OR (ub.blocker_id = u.id AND ub.blocked_id = $3))
        ORDER BY p.created_at DESC
        LIMIT $1 OFFSET $2"
    )
    .bind(per_page).bind(offset).bind(viewer_id).bind(&f_langs).bind(&f_countries)
    .fetch_all(state.db.pool()).await.map_err(AppError::Database)?;

    let total: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM posts p JOIN users u ON p.author_id = u.id
          WHERE p.is_permanent = TRUE AND p.is_removed = FALSE AND p.deleted_at IS NULL AND p.is_adult = FALSE
            AND (COALESCE(p.visibility::text, 'public') = 'public' OR p.author_id = $1
                 OR EXISTS (SELECT 1 FROM follows f WHERE f.follower_id = $1 AND f.following_id = p.author_id))
            AND (u.is_bot OR cardinality($2::text[]) = 0 OR p.lang = ANY($2) OR p.lang IS NULL OR p.lang = 'und')
            AND (u.is_bot OR cardinality($3::text[]) = 0 OR u.country_code = ANY($3))
            AND NOT EXISTS (SELECT 1 FROM user_blocks ub
                             WHERE (ub.blocker_id = $1 AND ub.blocked_id = u.id)
                                OR (ub.blocker_id = u.id AND ub.blocked_id = $1))"
    )
    .bind(viewer_id).bind(&f_langs).bind(&f_countries)
    .fetch_one(state.db.pool()).await.map_err(AppError::Database)?;

    let posts = rows.into_iter().map(row_to_feed_post).collect();
    Ok(Json(PagedResponse { success: true, data: posts, total, page, per_page }))
}

/// Resolve the caller's UUID from the JWT subject (wallet address or
/// `email:<uuid>` for the email-auth path).
/// The viewer's feed filters (languages, countries); empty = no filter.
async fn viewer_filters(state: &AppState, viewer_id: Uuid) -> (Vec<String>, Vec<String>) {
    sqlx::query_as::<_, (Vec<String>, Vec<String>)>(
        "SELECT COALESCE(feed_langs, '{}'), COALESCE(feed_countries, '{}') FROM user_settings WHERE user_id = $1"
    ).bind(viewer_id).fetch_optional(state.db.pool()).await.ok().flatten().unwrap_or_default()
}

pub(crate) async fn resolve_viewer_id(state: &AppState, auth: &AuthUser) -> AppResult<Uuid> {
    if let Some(rest) = auth.address.strip_prefix("email:") {
        return rest.parse::<Uuid>().map_err(|_| AppError::NotFound("Invalid user ID".into()));
    }
    sqlx::query_scalar("SELECT id FROM users WHERE wallet_address = $1")
        .bind(&auth.address)
        .fetch_optional(state.db.pool()).await.map_err(AppError::Database)?
        .ok_or_else(|| AppError::NotFound("User not found".into()))
}

/// One post by id, with exactly the shape and enrichment the feeds deliver
/// (media_url fallback, tip total, PPV price + unlock state for the viewer,
/// repost/promo metadata, bot flag). Used by GET /api/v1/posts/:id.
///
/// `viewer_id` is `None` for anonymous callers; PPV content then counts as
/// locked unless the post is free. Nullable author columns (a bot or an
/// email-only user has no wallet) are read as options — the old handler
/// decoded `wallet_address` as NOT NULL and answered 500 for every bot post.
pub async fn fetch_post(state: &AppState, post_id: Uuid, viewer_id: Option<Uuid>) -> AppResult<Option<FeedPost>> {
    let row = sqlx::query_as::<_, FeedRow>(
        "SELECT p.id, p.content, p.media_urls, p.is_nft, p.nft_token_id,
            p.like_count, p.reshare_count, p.comment_count,
            p.expires_at, p.created_at,
            u.id as author_id, u.wallet_address, u.display_name, u.avatar_url,
            u.username AS author_username, p.repost_count, COALESCE(p.visibility::text, 'public') AS visibility, p.is_adult AS is_adult,
            COALESCE(p.tip_total_yeet, 0.0) as tip_total_yeet,
            p.media_url, CAST(p.nft_price_yeet AS DOUBLE PRECISION), p.is_permanent, CAST(p.ppv_price_yeet AS DOUBLE PRECISION),
            p.reposted_from,
            (SELECT COALESCE(ou.display_name, ou.username) FROM users ou WHERE ou.id = (SELECT op.author_id FROM posts op WHERE op.id = p.reposted_from)) AS reposted_from_author_name,
            (SELECT ou.username FROM users ou WHERE ou.id = (SELECT op.author_id FROM posts op WHERE op.id = p.reposted_from)) AS reposted_from_author_username,
            p.promoted_live_id, p.pinned_until, p.lang, p.kind, u.is_bot AS author_is_bot, p.automation_kind,
            (p.ppv_price_yeet IS NULL OR p.ppv_price_yeet = 0 OR p.author_id = $2::uuid
              OR EXISTS(SELECT 1 FROM ppv_unlocks pu WHERE pu.user_id = $2::uuid AND pu.post_id = p.id)) AS is_unlocked,
            EXISTS(SELECT 1 FROM post_likes pl WHERE pl.post_id = p.id AND pl.user_id = $2::uuid) AS is_liked
        FROM posts p JOIN users u ON p.author_id = u.id
        WHERE p.id = $1 AND p.expires_at > NOW() AND p.is_removed = FALSE AND p.deleted_at IS NULL
          AND (COALESCE(p.visibility::text, 'public') = 'public' OR p.author_id = $2::uuid
               OR EXISTS (SELECT 1 FROM follows f WHERE f.follower_id = $2::uuid AND f.following_id = p.author_id))
          AND (p.is_adult = FALSE OR p.author_id = $2::uuid
               OR EXISTS (SELECT 1 FROM users v WHERE v.id = $2::uuid AND v.age_verified_at IS NOT NULL))
          AND ($3 = FALSE OR p.is_adult = FALSE)"
    )
    .bind(post_id).bind(viewer_id.unwrap_or(Uuid::nil()))
    .bind(crate::api::middleware::store_safe())
    .fetch_optional(state.db.pool()).await.map_err(AppError::Database)?;
    Ok(row.map(row_to_feed_post))
}

pub async fn get_following_feed(
    State(state): State<AppState>,
    auth: AuthUser,
    Query(q): Query<FeedQuery>,
) -> AppResult<Json<PagedResponse<FeedPost>>> {
    let page = q.page.unwrap_or(1).max(1);
    let per_page = q.per_page.unwrap_or(20).clamp(1, 50);
    let offset = (page - 1) * per_page;

    let user_id: Uuid = if let Some(uuid_str) = auth.address.strip_prefix("email:") {
        uuid_str.parse::<Uuid>().map_err(|_| AppError::NotFound("Invalid user ID".into()))?
    } else {
        sqlx::query_scalar("SELECT id FROM users WHERE wallet_address = $1")
            .bind(&auth.address)
            .fetch_optional(state.db.pool()).await.map_err(AppError::Database)?
            .ok_or_else(|| AppError::NotFound("User not found".into()))?
    };

    let rows = sqlx::query_as::<_, FeedRow>(
        "SELECT p.id, p.content, p.media_urls, p.is_nft, p.nft_token_id,
            p.like_count, p.reshare_count, p.comment_count,
            p.expires_at, p.created_at,
            u.id as author_id, u.wallet_address, u.display_name, u.avatar_url,
            u.username AS author_username, p.repost_count, COALESCE(p.visibility::text, 'public') AS visibility, p.is_adult AS is_adult,
            COALESCE(p.tip_total_yeet, 0.0) as tip_total_yeet,
            p.media_url, CAST(p.nft_price_yeet AS DOUBLE PRECISION), p.is_permanent, CAST(p.ppv_price_yeet AS DOUBLE PRECISION),
            p.reposted_from,
            (SELECT COALESCE(ou.display_name, ou.username) FROM users ou WHERE ou.id = (SELECT op.author_id FROM posts op WHERE op.id = p.reposted_from)) AS reposted_from_author_name,
            (SELECT ou.username FROM users ou WHERE ou.id = (SELECT op.author_id FROM posts op WHERE op.id = p.reposted_from)) AS reposted_from_author_username,
            p.promoted_live_id, p.pinned_until, p.lang, p.kind, u.is_bot AS author_is_bot, p.automation_kind,
            (p.ppv_price_yeet IS NULL OR p.ppv_price_yeet = 0 OR p.author_id = $1
              OR EXISTS(SELECT 1 FROM ppv_unlocks pu WHERE pu.user_id = $1 AND pu.post_id = p.id)) AS is_unlocked,
            EXISTS(SELECT 1 FROM post_likes pl WHERE pl.post_id = p.id AND pl.user_id = $1) AS is_liked
        FROM posts p JOIN users u ON p.author_id = u.id
        JOIN follows f ON f.following_id = p.author_id
        WHERE f.follower_id = $1 AND p.expires_at > NOW() AND p.deleted_at IS NULL AND p.is_adult = FALSE AND p.is_removed = FALSE
          AND NOT EXISTS (SELECT 1 FROM user_blocks ub
                           WHERE (ub.blocker_id = $1 AND ub.blocked_id = u.id)
                              OR (ub.blocker_id = u.id AND ub.blocked_id = $1))
        ORDER BY (p.pinned_until IS NOT NULL AND p.pinned_until > NOW()) DESC,
                 p.pinned_until DESC NULLS LAST,
                 p.created_at DESC
        LIMIT $2 OFFSET $3"
    )
    .bind(user_id).bind(per_page).bind(offset)
    .fetch_all(state.db.pool()).await.map_err(AppError::Database)?;

    let total: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM posts p JOIN follows f ON f.following_id = p.author_id
        WHERE f.follower_id = $1 AND p.expires_at > NOW() AND p.deleted_at IS NULL
          AND p.is_adult = FALSE AND p.is_removed = FALSE
          AND NOT EXISTS (SELECT 1 FROM user_blocks ub
                           WHERE (ub.blocker_id = $1 AND ub.blocked_id = p.author_id)
                              OR (ub.blocker_id = p.author_id AND ub.blocked_id = $1))"
    )
    .bind(user_id)
    .fetch_one(state.db.pool()).await.map_err(AppError::Database)?;

    let posts = rows.into_iter().map(row_to_feed_post).collect();
    Ok(Json(PagedResponse { success: true, data: posts, total, page, per_page }))
}

fn row_to_feed_post(r: FeedRow) -> FeedPost {
    let media_url = r.media_url.or_else(|| r.media_urls.and_then(|v| v.into_iter().next()));
    // Pay-per-view: the paid asset is the media. Never hand the URL to a
    // viewer who has not unlocked it — the old client-side blur was the only
    // "lock" (audit C-C3). Price and ppv flags stay so the card renders the
    // locked tile and the unlock button.
    let locked = r.ppv_price_yeet.map(|p| p > 0.0).unwrap_or(false) && !r.is_unlocked.unwrap_or(false);
    let media_url = if locked { None } else { media_url };
    FeedPost {
        id: r.id,
        content: r.content,
        media_url,
        is_adult: r.is_adult.unwrap_or(false),
        is_nft: r.is_nft,
        like_count: r.like_count as i32,
        reshare_count: r.reshare_count as i32,
        comment_count: r.comment_count as i32,
        is_liked: r.is_liked.unwrap_or(false),
        repost_count: r.repost_count.unwrap_or(0),
        // The API speaks 'public' / 'followers'; the enum value is 'followers_only'.
        visibility: match r.visibility.as_deref() { Some("public") | None => "public".into(), _ => "followers".into() },
        expires_at: r.expires_at,
        created_at: r.created_at,
        author: FeedPostAuthor {
            id: r.author_id,
            wallet_address: r.wallet_address,
            username: r.author_username,
            display_name: r.display_name,
            avatar_url: r.avatar_url,
            is_bot: r.author_is_bot.unwrap_or(false),
        },
        tip_total_yeet: r.tip_total_yeet,
        nft_price_yeet: r.nft_price_yeet,
        is_permanent: r.is_permanent.unwrap_or(false),
        ppv_price_yeet: r.ppv_price_yeet,
        is_unlocked: r.is_unlocked.unwrap_or(false),
        reposted_from: r.reposted_from,
        reposted_from_author_name: r.reposted_from_author_name,
        reposted_from_author_username: r.reposted_from_author_username,
        promoted_live_id: r.promoted_live_id,
        pinned_until: r.pinned_until,
        lang: r.lang,
        kind: r.kind,
        automation_kind: r.automation_kind,
    }
}

pub async fn get_user_posts(
    State(state): State<AppState>,
    Path(address): Path<String>,
    Query(q): Query<FeedQuery>,
    auth: AuthUser,
) -> AppResult<Json<PagedResponse<FeedPost>>> {
    // Login required: profile timelines (incl. permanent posts) are
    // gated like the main feed — anonymous callers get a 401 rather
    // than seeing any content.
    let viewer = Some(auth);
    let page = q.page.unwrap_or(1).max(1);
    let per_page = q.per_page.unwrap_or(20).clamp(1, 50);
    let offset = (page - 1) * per_page;

    let user_id: Uuid = if let Ok(uuid) = address.parse::<Uuid>() {
        uuid
    } else {
        sqlx::query_scalar("SELECT id FROM users WHERE wallet_address = $1")
            .bind(address.to_lowercase())
            .fetch_optional(state.db.pool()).await.map_err(AppError::Database)?
            .ok_or_else(|| AppError::NotFound("User not found".into()))?
    };

    // Block check: if either party has blocked the other, hide the timeline
    // entirely (404). Defense-in-depth on top of the client-side guard.
    if let Some(auth) = viewer.as_ref() {
        if let Ok(viewer_id) = resolve_viewer_id(&state, auth).await {
            if viewer_id != user_id {
                let blocked: bool = sqlx::query_scalar(
                    "SELECT EXISTS(SELECT 1 FROM user_blocks
                       WHERE (blocker_id = $1 AND blocked_id = $2)
                          OR (blocker_id = $2 AND blocked_id = $1))"
                ).bind(viewer_id).bind(user_id)
                 .fetch_one(state.db.pool()).await.map_err(AppError::Database)?;
                if blocked {
                    return Ok(Json(PagedResponse { success: true, data: vec![], total: 0, page, per_page }));
                }
            }
        }
    }

    // Viewers that haven't completed the face scan (or are anonymous) never see 18+ posts,
    // even if they follow the author. Exception: a user always sees their
    // own 18+ posts on their own profile, regardless of the verification
    // status of the viewer — they uploaded it, they obviously consented.
    let viewer_verified = viewer_is_age_verified(&state, viewer.as_ref()).await;
    let viewer_is_author = match viewer.as_ref() {
        Some(a) => resolve_viewer_id(&state, a).await.ok() == Some(user_id),
        None => false,
    };
    // The Google Play app never shows 18+ posts, not even the author's own.
    let allow_adult = (viewer_verified || viewer_is_author) && !crate::api::middleware::store_safe();
    let include_adult_sql = if allow_adult { "" } else { " AND p.is_adult = FALSE" };
    let include_adult_count_sql = if allow_adult { "" } else { " AND is_adult = FALSE" };

    // For anonymous viewers we still want the column shape consistent;
    // a zero-UUID never matches any author / unlock row so is_unlocked
    // ends up false for any PPV post (correct: they need to log in).
    let viewer_for_unlock: Uuid = match viewer.as_ref() {
        Some(a) => resolve_viewer_id(&state, a).await.unwrap_or_else(|_| Uuid::nil()),
        None => Uuid::nil(),
    };

    let list_sql = format!(
        "SELECT p.id, p.content, p.media_urls, p.is_nft, p.nft_token_id,
            p.like_count, p.reshare_count, p.comment_count,
            p.expires_at, p.created_at,
            u.id as author_id, u.wallet_address, u.display_name, u.avatar_url,
            u.username AS author_username, p.repost_count, COALESCE(p.visibility::text, 'public') AS visibility, p.is_adult AS is_adult,
            COALESCE(p.tip_total_yeet, 0.0) as tip_total_yeet,
            p.media_url, CAST(p.nft_price_yeet AS DOUBLE PRECISION), p.is_permanent, CAST(p.ppv_price_yeet AS DOUBLE PRECISION),
            p.reposted_from,
            (SELECT COALESCE(ou.display_name, ou.username) FROM users ou WHERE ou.id = (SELECT op.author_id FROM posts op WHERE op.id = p.reposted_from)) AS reposted_from_author_name,
            (SELECT ou.username FROM users ou WHERE ou.id = (SELECT op.author_id FROM posts op WHERE op.id = p.reposted_from)) AS reposted_from_author_username,
            p.promoted_live_id, p.pinned_until, p.lang, p.kind, u.is_bot AS author_is_bot, p.automation_kind,
            (p.ppv_price_yeet IS NULL OR p.ppv_price_yeet = 0 OR p.author_id = $4
              OR EXISTS(SELECT 1 FROM ppv_unlocks pu WHERE pu.user_id = $4 AND pu.post_id = p.id)) AS is_unlocked,
            EXISTS(SELECT 1 FROM post_likes pl WHERE pl.post_id = p.id AND pl.user_id = $4) AS is_liked
        FROM posts p JOIN users u ON p.author_id = u.id
        WHERE p.author_id = $1 AND p.expires_at > NOW()
          AND p.is_removed = FALSE AND p.deleted_at IS NULL{}
          AND (COALESCE(p.visibility::text, 'public') = 'public' OR p.author_id = $4
               OR EXISTS (SELECT 1 FROM follows f WHERE f.follower_id = $4 AND f.following_id = p.author_id))
        ORDER BY (p.pinned_until IS NOT NULL AND p.pinned_until > NOW()) DESC,
                 p.pinned_until DESC NULLS LAST,
                 p.created_at DESC
        LIMIT $2 OFFSET $3",
        include_adult_sql
    );
    // Dynamic SQL audited for sqlx 0.9 (`SqlSafeStr`): only constant fragments or
    // whitelisted identifiers are interpolated; every user-supplied value is bound.
    let rows = sqlx::query_as::<_, FeedRow>(sqlx::AssertSqlSafe(list_sql.as_str()))
        .bind(user_id).bind(per_page).bind(offset).bind(viewer_for_unlock)
        .fetch_all(state.db.pool()).await.map_err(AppError::Database)?;

    let count_sql = format!(
        "SELECT COUNT(*) FROM posts p
         WHERE p.author_id = $1 AND p.expires_at > NOW() AND p.deleted_at IS NULL AND p.is_removed = FALSE{}
           AND (COALESCE(p.visibility::text, 'public') = 'public' OR p.author_id = $2
                OR EXISTS (SELECT 1 FROM follows f WHERE f.follower_id = $2 AND f.following_id = p.author_id))",
        include_adult_count_sql
    );
    let total: i64 = sqlx::query_scalar(sqlx::AssertSqlSafe(count_sql.as_str()))
        .bind(user_id).bind(viewer_for_unlock)
        .fetch_one(state.db.pool()).await.map_err(AppError::Database)?;

    let posts = rows.into_iter().map(row_to_feed_post).collect();
    Ok(Json(PagedResponse { success: true, data: posts, total, page, per_page }))
}

pub(crate) async fn viewer_is_age_verified(state: &AppState, viewer: Option<&AuthUser>) -> bool {
    let Some(v) = viewer else { return false; };
    let key = v.address.strip_prefix("email:").unwrap_or(&v.address);
    let verified: Option<bool> = if let Ok(uuid) = key.parse::<Uuid>() {
        sqlx::query_scalar("SELECT age_verified_at IS NOT NULL FROM users WHERE id = $1")
            .bind(uuid).fetch_optional(state.db.pool()).await.ok().flatten()
    } else {
        sqlx::query_scalar("SELECT age_verified_at IS NOT NULL FROM users WHERE wallet_address = $1")
            .bind(key.to_lowercase()).fetch_optional(state.db.pool()).await.ok().flatten()
    };
    verified.unwrap_or(false)
}

pub async fn get_adult_feed(
    State(state): State<AppState>,
    auth: AuthUser,
    Query(q): Query<FeedQuery>,
) -> AppResult<Json<PagedResponse<FeedPost>>> {
    if crate::api::middleware::store_safe() {
        return Err(AppError::Forbidden("STORE_NO_ADULT: 18+ content is not available in the Android app".into()));
    }
    // Adult feed requires an authenticated + age-verified account
    if !viewer_is_age_verified(&state, Some(&auth)).await {
        return Err(AppError::Forbidden("Age verification required".into()));
    }
    let page = q.page.unwrap_or(1).max(1);
    let per_page = q.per_page.unwrap_or(20).clamp(1, 50);
    let offset = (page - 1) * per_page;
    let viewer_id = resolve_viewer_id(&state, &auth).await?;
    let (f_langs, f_countries) = viewer_filters(&state, viewer_id).await;

    let rows = sqlx::query_as::<_, FeedRow>(
        "SELECT p.id, p.content, p.media_urls, p.is_nft, p.nft_token_id,
            p.like_count, p.reshare_count, p.comment_count,
            p.expires_at, p.created_at,
            u.id as author_id, u.wallet_address, u.display_name, u.avatar_url,
            u.username AS author_username, p.repost_count, COALESCE(p.visibility::text, 'public') AS visibility, p.is_adult AS is_adult,
            COALESCE(p.tip_total_yeet, 0.0) as tip_total_yeet,
            p.media_url, CAST(p.nft_price_yeet AS DOUBLE PRECISION), p.is_permanent, CAST(p.ppv_price_yeet AS DOUBLE PRECISION),
            p.lang, p.kind, u.is_bot AS author_is_bot, p.automation_kind,
            p.reposted_from,
            (SELECT COALESCE(ou.display_name, ou.username) FROM users ou WHERE ou.id = (SELECT op.author_id FROM posts op WHERE op.id = p.reposted_from)) AS reposted_from_author_name,
            (SELECT ou.username FROM users ou WHERE ou.id = (SELECT op.author_id FROM posts op WHERE op.id = p.reposted_from)) AS reposted_from_author_username,
            p.promoted_live_id, p.pinned_until,
            (p.ppv_price_yeet IS NULL OR p.ppv_price_yeet = 0 OR p.author_id = $5
              OR EXISTS(SELECT 1 FROM ppv_unlocks pu WHERE pu.user_id = $5 AND pu.post_id = p.id)) AS is_unlocked,
            EXISTS(SELECT 1 FROM post_likes pl WHERE pl.post_id = p.id AND pl.user_id = $5) AS is_liked
        FROM posts p JOIN users u ON p.author_id = u.id
        WHERE p.expires_at > NOW() AND p.is_removed = FALSE
          AND p.deleted_at IS NULL AND p.is_adult = TRUE
          AND (cardinality($3::text[]) = 0 OR p.lang = ANY($3) OR p.lang IS NULL OR p.lang = 'und')
          AND (cardinality($4::text[]) = 0 OR u.country_code = ANY($4))
          AND NOT EXISTS (SELECT 1 FROM user_blocks ub
                           WHERE (ub.blocker_id = $5 AND ub.blocked_id = u.id)
                              OR (ub.blocker_id = u.id AND ub.blocked_id = $5))
        ORDER BY (p.pinned_until IS NOT NULL AND p.pinned_until > NOW()) DESC,
                 p.pinned_until DESC NULLS LAST,
                 p.created_at DESC
        LIMIT $1 OFFSET $2"
    )
    .bind(per_page).bind(offset).bind(&f_langs).bind(&f_countries).bind(viewer_id)
    .fetch_all(state.db.pool()).await.map_err(AppError::Database)?;

    let total: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM posts p JOIN users u ON p.author_id = u.id
          WHERE p.expires_at > NOW() AND p.deleted_at IS NULL AND p.is_adult = TRUE AND p.is_removed = FALSE
            AND (cardinality($1::text[]) = 0 OR p.lang = ANY($1) OR p.lang IS NULL OR p.lang = 'und')
            AND (cardinality($2::text[]) = 0 OR u.country_code = ANY($2))
            AND NOT EXISTS (SELECT 1 FROM user_blocks ub
                             WHERE (ub.blocker_id = $3 AND ub.blocked_id = u.id)
                                OR (ub.blocker_id = u.id AND ub.blocked_id = $3))"
    )
    .bind(&f_langs).bind(&f_countries).bind(viewer_id)
    .fetch_one(state.db.pool()).await.map_err(AppError::Database)?;

    let posts = rows.into_iter().map(row_to_feed_post).collect();
    Ok(Json(PagedResponse { success: true, data: posts, total, page, per_page }))
}
