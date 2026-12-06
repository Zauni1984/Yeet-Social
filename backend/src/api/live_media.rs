//! Built-in live mode: media transport without a media server.
//!
//! The host's browser records the camera in short self-contained segments
//! (a few seconds each) and uploads them one by one; viewers poll a playlist
//! and play the segments in order. Latency is a handful of seconds, and the
//! whole thing runs on the API server plus the uploads directory.
//!
//! Lifecycle, listing, tips and promotions stay in `api::lives`; this module
//! only carries the media.
use axum::{body::Bytes, extract::{Path, Query, State}, http::HeaderMap, Json};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use uuid::Uuid;

use crate::{AppError, AppResult, AppState, models::ApiResponse};
use crate::api::middleware::AuthUser;

/// Upper bound for one segment. At the recorder's ~1.1 Mbit/s a 4 s segment
/// is about 0.6 MB; the cap leaves room for bitrate spikes.
pub const SEGMENT_MAX_BYTES: usize = 6 * 1024 * 1024;
/// Segments kept on disk per live (about two minutes).
const KEEP_SEGMENTS: i32 = 30;
/// Segments handed to a viewer per playlist call.
const PLAYLIST_SEGMENTS: i64 = 6;
/// A live whose host sent nothing for this long is treated as over.
pub const STALE_AFTER_SECS: i64 = 90;

/// A viewer counts as present while its player polled the playlist within
/// this window (the player polls every 2 s).
const PRESENCE_SECS: u64 = 12;

type Presence = std::collections::HashMap<Uuid, std::collections::HashMap<String, std::time::Instant>>;
fn presence() -> &'static std::sync::Mutex<Presence> {
    static P: std::sync::OnceLock<std::sync::Mutex<Presence>> = std::sync::OnceLock::new();
    P.get_or_init(Default::default)
}

/// Record that `viewer` is watching `live` and return how many are.
/// Counting polls instead of join/leave calls keeps the number right when
/// a viewer just closes the tab or loses the connection.
fn touch_presence(live: Uuid, viewer: String) -> i32 {
    let now = std::time::Instant::now();
    let mut map = presence().lock().unwrap_or_else(|e| e.into_inner());
    let seen = map.entry(live).or_default();
    if seen.len() < 50_000 || seen.contains_key(&viewer) { seen.insert(viewer, now); }
    seen.retain(|_, t| now.duration_since(*t).as_secs() < PRESENCE_SECS);
    seen.len() as i32
}

/// Current viewer numbers for every live with recent viewers; lives whose
/// last viewer left drop to zero once and are then forgotten.
fn presence_counts() -> Vec<(Uuid, i32)> {
    let now = std::time::Instant::now();
    let mut map = presence().lock().unwrap_or_else(|e| e.into_inner());
    let mut out = Vec::new();
    map.retain(|id, seen| {
        seen.retain(|_, t| now.duration_since(*t).as_secs() < PRESENCE_SECS);
        out.push((*id, seen.len() as i32));
        !seen.is_empty()
    });
    out
}

fn live_dir(stream_key: &str) -> PathBuf {
    crate::api::uploads::uploads_dir().join("live").join(stream_key)
}

/// Random, unguessable directory name for a live's segments.
pub fn new_stream_key() -> String {
    use rand::RngCore;
    let mut b = [0u8; 16];
    rand::thread_rng().fill_bytes(&mut b);
    b.iter().map(|x| format!("{x:02x}")).collect()
}

/// Remove a live's segment files and rows. Best effort; called when a live
/// ends and by the periodic sweep.
pub async fn cleanup(pool: &sqlx::PgPool, live_id: Uuid) {
    let key: Option<String> = sqlx::query_scalar("SELECT stream_key FROM lives WHERE id = $1")
        .bind(live_id).fetch_optional(pool).await.ok().flatten().flatten();
    if let Some(k) = key {
        if k.len() == 32 && k.chars().all(|c| c.is_ascii_hexdigit()) {
            let _ = tokio::fs::remove_dir_all(live_dir(&k)).await;
        }
    }
    let _ = sqlx::query("DELETE FROM live_segments WHERE live_id = $1").bind(live_id).execute(pool).await;
}

/// Container check by magic bytes: the declared type alone is not trusted.
fn sniff_ext(bytes: &[u8]) -> Option<&'static str> {
    if bytes.len() >= 12 && &bytes[4..8] == b"ftyp" { return Some("mp4"); }
    if bytes.len() >= 4 && bytes[0..4] == [0x1A, 0x45, 0xDF, 0xA3] { return Some("webm"); }
    None
}

#[derive(Debug, Deserialize)]
pub struct SegmentQuery {
    pub seq: i32,
    /// Recorded length in milliseconds, as measured by the host.
    pub dur: Option<i32>,
}

#[derive(Debug, Serialize)]
pub struct SegmentAck { pub seq: i32 }

/// POST /api/v1/lives/:id/segments?seq=N&dur=ms — host uploads one segment
/// (raw body, `video/mp4` or `video/webm`).
pub async fn upload_segment(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
    Query(q): Query<SegmentQuery>,
    _headers: HeaderMap,
    body: Bytes,
) -> AppResult<Json<ApiResponse<SegmentAck>>> {
    crate::api::lives::ensure_lives_feature()?;
    if body.is_empty() || body.len() > SEGMENT_MAX_BYTES {
        return Err(AppError::Validation("Segment size out of range".into()));
    }
    if q.seq < 0 { return Err(AppError::Validation("seq must not be negative".into())); }
    let ext = sniff_ext(&body)
        .ok_or_else(|| AppError::Validation("Segment must be an MP4 or WebM file".into()))?;
    let user_id = crate::api::users::resolve_user_id(&state, &auth.address).await?;
    // At most one segment per second per host, with a little burst for retries.
    crate::api::middleware::limit(&state, "live_segment", &user_id.to_string(), 10, 15, 60, 60).await?;

    let row: Option<(Uuid, String, Option<String>)> = sqlx::query_as(
        "SELECT host_user_id, status, stream_key FROM lives WHERE id = $1"
    ).bind(id).fetch_optional(state.db.pool()).await.map_err(AppError::Database)?;
    let (host_id, status, key) = row.ok_or_else(|| AppError::NotFound("Live not found".into()))?;
    if host_id != user_id {
        return Err(AppError::Forbidden("Only the host can send media".into()));
    }
    if status != "live" {
        return Err(AppError::Validation("LIVE_NOT_RUNNING: this live is not running".into()));
    }
    let key = key.filter(|k| k.len() == 32 && k.chars().all(|c| c.is_ascii_hexdigit()))
        .ok_or_else(|| AppError::Validation("LIVE_NOT_RUNNING: this live has not been started".into()))?;

    let last: Option<i32> = sqlx::query_scalar("SELECT MAX(seq) FROM live_segments WHERE live_id = $1")
        .bind(id).fetch_one(state.db.pool()).await.map_err(AppError::Database)?;
    if let Some(l) = last {
        if q.seq <= l { return Ok(Json(ApiResponse::ok(SegmentAck { seq: l }))); } // retry of a stored one
    }

    let dir = live_dir(&key);
    tokio::fs::create_dir_all(&dir).await
        .map_err(|e| AppError::Internal(format!("live dir: {e}")))?;
    // Write under a temporary name first: a viewer must never fetch half a file.
    let tmp = dir.join(format!("{}.{ext}.part", q.seq));
    let fin = dir.join(format!("{}.{ext}", q.seq));
    tokio::fs::write(&tmp, &body).await.map_err(|e| AppError::Internal(format!("segment write: {e}")))?;
    tokio::fs::rename(&tmp, &fin).await.map_err(|e| AppError::Internal(format!("segment rename: {e}")))?;

    let dur = q.dur.unwrap_or(4000).clamp(500, 20_000);
    sqlx::query(
        "INSERT INTO live_segments (live_id, seq, ext, duration_ms, bytes) VALUES ($1, $2, $3, $4, $5)
         ON CONFLICT (live_id, seq) DO NOTHING"
    ).bind(id).bind(q.seq).bind(ext).bind(dur).bind(body.len() as i32)
     .execute(state.db.pool()).await.map_err(AppError::Database)?;

    // Drop what viewers can no longer need.
    let old: Vec<(i32, String)> = sqlx::query_as(
        "DELETE FROM live_segments WHERE live_id = $1 AND seq < $2 RETURNING seq, ext"
    ).bind(id).bind(q.seq - KEEP_SEGMENTS).fetch_all(state.db.pool()).await.unwrap_or_default();
    for (s, e) in old {
        let _ = tokio::fs::remove_file(dir.join(format!("{s}.{e}"))).await;
    }
    Ok(Json(ApiResponse::ok(SegmentAck { seq: q.seq })))
}

#[derive(Debug, Serialize)]
pub struct PlaylistSegment { pub seq: i32, pub url: String, pub duration_ms: i32 }

#[derive(Debug, Serialize)]
pub struct Playlist {
    /// `scheduled` | `live` | `ended` | `cancelled`
    pub status: String,
    /// The newest segments, oldest first. Empty until the host has sent some.
    pub segments: Vec<PlaylistSegment>,
    /// `video/mp4` or `video/webm`, so a viewer can tell early whether its
    /// browser can play the stream.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mime: Option<&'static str>,
    /// People watching right now (built-in mode counts playlist polls).
    pub viewer_count: i32,
    pub tip_total_yeet: f64,
}

/// GET /api/v1/lives/:id/playlist — what a viewer should play next.
pub async fn playlist(
    State(state): State<AppState>,
    auth_opt: Option<AuthUser>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> AppResult<Json<ApiResponse<Playlist>>> {
    crate::api::lives::ensure_lives_feature()?;
    let row: Option<(String, Option<String>, bool)> = sqlx::query_as(
        "SELECT status, stream_key, is_adult FROM lives WHERE id = $1"
    ).bind(id).fetch_optional(state.db.pool()).await.map_err(AppError::Database)?;
    let (status, key, is_adult) = row.ok_or_else(|| AppError::NotFound("Live not found".into()))?;
    // Same gate as 18+ posts: not in the Play app, otherwise signed in and age-verified.
    if is_adult && crate::api::middleware::store_safe() {
        return Err(AppError::Forbidden("STORE_NO_ADULT: 18+ content is not available in the Android app".into()));
    }
    if is_adult && !crate::api::feed::viewer_is_age_verified(&state, auth_opt.as_ref()).await {
        return Err(AppError::Forbidden("Age verification required for 18+ lives".into()));
    }
    let mut segments = Vec::new();
    let mut mime = None;
    if status == "live" {
        if let Some(k) = key.filter(|k| k.len() == 32 && k.chars().all(|c| c.is_ascii_hexdigit())) {
            let rows: Vec<(i32, String, i32)> = sqlx::query_as(
                "SELECT seq, ext, duration_ms FROM live_segments WHERE live_id = $1 ORDER BY seq DESC LIMIT $2"
            ).bind(id).bind(PLAYLIST_SEGMENTS).fetch_all(state.db.pool()).await.map_err(AppError::Database)?;
            for (seq, ext, duration_ms) in rows.into_iter().rev() {
                mime = Some(if ext == "mp4" { "video/mp4" } else { "video/webm" });
                segments.push(PlaylistSegment { seq, url: format!("/uploads/live/{k}/{seq}.{ext}"), duration_ms });
            }
        }
    }
    let mut viewer_count = 0;
    if status == "live" {
        let who = match auth_opt.as_ref() {
            Some(a) => format!("u:{}", a.address),
            None => format!("ip:{}", crate::api::middleware::client_ip(&headers)),
        };
        viewer_count = touch_presence(id, who);
        let _ = sqlx::query("UPDATE lives SET viewer_count = $1 WHERE id = $2 AND viewer_count <> $1")
            .bind(viewer_count).bind(id).execute(state.db.pool()).await;
    }
    let tip_total_yeet: f64 = sqlx::query_scalar(
        "SELECT COALESCE(SUM(amount::float8), 0.0) FROM tips WHERE live_id = $1 AND currency = 'YEET'"
    ).bind(id).fetch_one(state.db.pool()).await.unwrap_or(0.0);
    Ok(Json(ApiResponse::ok(Playlist { status, segments, mime, viewer_count, tip_total_yeet })))
}

/// Ends built-in lives whose host stopped sending (closed tab, lost network)
/// so they do not stay listed as live. Runs for the lifetime of the server.
pub async fn start_stale_job(state: AppState) {
    let mut ticker = tokio::time::interval(std::time::Duration::from_secs(30));
    loop {
        ticker.tick().await;
        // With a LiveKit server the media does not pass through here.
        if crate::services::livekit::config_from_env().is_some() { continue; }
        let ended: Vec<Uuid> = sqlx::query_scalar(
            "UPDATE lives l SET status = 'ended', ended_at = NOW()
              WHERE l.status = 'live' AND l.stream_key IS NOT NULL
                AND COALESCE((SELECT MAX(s.created_at) FROM live_segments s WHERE s.live_id = l.id),
                             l.started_at + make_interval(secs => $2)) < NOW() - make_interval(secs => $1)
             RETURNING l.id"
        ).bind(STALE_AFTER_SECS as f64).bind(STALE_AFTER_SECS as f64)
         .fetch_all(state.db.pool()).await.unwrap_or_default();
        for id in ended { cleanup(state.db.pool(), id).await; }
        // Viewers who left stop polling, so nobody triggers the update above.
        for (id, n) in presence_counts() {
            let _ = sqlx::query("UPDATE lives SET viewer_count = $1 WHERE id = $2 AND viewer_count <> $1")
                .bind(n).bind(id).execute(state.db.pool()).await;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sniffs_containers() {
        assert_eq!(sniff_ext(&[0, 0, 0, 0x1c, b'f', b't', b'y', b'p', b'i', b's', b'o', b'm']), Some("mp4"));
        assert_eq!(sniff_ext(&[0x1A, 0x45, 0xDF, 0xA3, 1, 2, 3]), Some("webm"));
        assert_eq!(sniff_ext(b"<html><script>"), None);
        assert_eq!(sniff_ext(&[]), None);
    }

    #[test]
    fn stream_keys_are_32_hex_and_differ() {
        let a = new_stream_key(); let b = new_stream_key();
        assert_eq!(a.len(), 32);
        assert!(a.chars().all(|c| c.is_ascii_hexdigit()));
        assert_ne!(a, b);
    }
}
