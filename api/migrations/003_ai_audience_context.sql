-- Migration 003: seed default ai_audience_context setting
INSERT OR IGNORE INTO app_settings (key, value) VALUES ('ai_audience_context', '');
