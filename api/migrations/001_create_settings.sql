-- App-wide key-value settings
-- Known keys: ollama_url, ollama_model, ollama_timeout_secs
CREATE TABLE IF NOT EXISTS app_settings (
    key   TEXT PRIMARY KEY,
    value TEXT NOT NULL
);

-- Seed defaults
INSERT OR IGNORE INTO app_settings (key, value) VALUES
    ('ollama_url',          'http://localhost:11434'),
    ('ollama_model',        'gemma4:e4b'),
    ('ollama_timeout_secs', '60');
