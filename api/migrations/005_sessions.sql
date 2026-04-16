-- Persistent session store so video sessions survive server restarts.
-- uploaded_photos are omitted — they are not needed to restore GIF/export.
CREATE TABLE IF NOT EXISTS sessions (
    session_id    TEXT    NOT NULL PRIMARY KEY,
    file_path     TEXT    NOT NULL,
    duration      REAL    NOT NULL DEFAULT 0,
    width         INTEGER NOT NULL DEFAULT 0,
    height        INTEGER NOT NULL DEFAULT 0,
    created_at    INTEGER NOT NULL DEFAULT 0,
    is_photo_only INTEGER NOT NULL DEFAULT 0  -- boolean stored as 0/1
);
