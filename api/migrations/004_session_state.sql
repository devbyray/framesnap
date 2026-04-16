-- AI scan proposals per session (persisted between page reloads)
CREATE TABLE IF NOT EXISTS scan_proposals (
    session_id  TEXT    NOT NULL,
    id          TEXT    NOT NULL,
    timestamp   REAL    NOT NULL,
    score       INTEGER NOT NULL,
    description TEXT    NOT NULL DEFAULT '',
    accepted    INTEGER NOT NULL DEFAULT 1,  -- boolean stored as 0/1
    created_at  TEXT    NOT NULL DEFAULT (datetime('now')),
    PRIMARY KEY (session_id, id)
);

-- GIF clip slot metadata per session
CREATE TABLE IF NOT EXISTS gif_slots (
    session_id  TEXT NOT NULL,
    id          TEXT NOT NULL,
    start       REAL NOT NULL,
    end         REAL NOT NULL,
    quality     TEXT NOT NULL DEFAULT 'medium',
    created_at  TEXT NOT NULL DEFAULT (datetime('now')),
    updated_at  TEXT NOT NULL DEFAULT (datetime('now')),
    PRIMARY KEY (session_id, id)
);
