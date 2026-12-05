-- Built-in live mode: the host's browser records short video segments and
-- uploads them; viewers play them back in order. No media server involved.
--
-- stream_key: random path component under /uploads/live/, so segment URLs
-- cannot be guessed from the live id (18+ lives are gated on the playlist).
ALTER TABLE lives ADD COLUMN IF NOT EXISTS stream_key TEXT;

CREATE TABLE IF NOT EXISTS live_segments (
  live_id     UUID        NOT NULL REFERENCES lives(id) ON DELETE CASCADE,
  seq         INTEGER     NOT NULL,
  ext         TEXT        NOT NULL,           -- 'mp4' | 'webm'
  duration_ms INTEGER     NOT NULL,
  bytes       INTEGER     NOT NULL,
  created_at  TIMESTAMPTZ NOT NULL DEFAULT NOW(),
  PRIMARY KEY (live_id, seq)
);
