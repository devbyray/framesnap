-- Singleton row (id = 1) storing the user's watermark defaults.
-- All columns nullable so the user can clear individual settings.
CREATE TABLE IF NOT EXISTS watermark_defaults (
    id            INTEGER PRIMARY KEY CHECK (id = 1),
    wm_type       TEXT,       -- 'text' | 'image' | null
    text          TEXT,
    color         TEXT,
    bg_color      TEXT,
    font_size     INTEGER,
    text_opacity  REAL,
    bg_opacity    REAL,
    image_opacity REAL,
    position      TEXT,
    margin        INTEGER,
    image_size    INTEGER,
    locked        INTEGER NOT NULL DEFAULT 0
);

INSERT OR IGNORE INTO watermark_defaults (id, locked) VALUES (1, 0);
