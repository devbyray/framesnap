use anyhow::Result;
use sqlx::{SqlitePool, sqlite::SqliteConnectOptions};
use std::{path::PathBuf, str::FromStr};

use crate::models::session::{SessionStore, VideoSession};

/// Resolve the path for the SQLite settings database.
/// - Env var `FRAMESNAP_DB_PATH` overrides everything.
/// - Otherwise: `~/.framesnap/settings.db`.
/// - Falls back to `./framesnap_settings.db` if the home dir cannot be determined.
pub fn db_path() -> PathBuf {
	if let Ok(p) = std::env::var("FRAMESNAP_DB_PATH") {
		return PathBuf::from(p);
	}
	let base = dirs::home_dir()
		.map(|h| h.join(".framesnap"))
		.unwrap_or_else(|| PathBuf::from("."));
	base.join("settings.db")
}

/// Create the database connection pool, create the parent directory if needed,
/// and run all pending SQL migrations from the `migrations/` directory.
///
/// After migrations, apply any env-var overrides so Docker users get sensible
/// defaults without having to manually edit Settings:
/// - `FRAMESNAP_OLLAMA_URL` → `app_settings.ollama_url`
pub async fn init_pool() -> Result<SqlitePool> {
	let path = db_path();
	if let Some(parent) = path.parent() {
		std::fs::create_dir_all(parent)?;
	}

	let opts = SqliteConnectOptions::from_str(&format!("sqlite://{}", path.display()))?
		.create_if_missing(true);

	let pool = SqlitePool::connect_with(opts).await?;

	// Run embedded migrations from api/migrations/
	sqlx::migrate!("./migrations").run(&pool).await?;

	// If FRAMESNAP_OLLAMA_URL is set (e.g. in docker-compose), upsert it so
	// Docker users don't have to manually change localhost → host.docker.internal.
	if let Ok(url) = std::env::var("FRAMESNAP_OLLAMA_URL") {
		if !url.trim().is_empty() {
			let _ = sqlx::query(
				"INSERT INTO app_settings (key, value) VALUES ('ollama_url', ?) \
				 ON CONFLICT(key) DO UPDATE SET value = excluded.value",
			)
			.bind(&url)
			.execute(&pool)
			.await;
			tracing::info!("Ollama URL set from FRAMESNAP_OLLAMA_URL: {url}");
		}
	}

	Ok(pool)
}

// ── Session persistence helpers ───────────────────────────────────────────────

/// Persist a session to the DB (upsert).
pub async fn persist_session(pool: &SqlitePool, s: &VideoSession) {
	let _ = sqlx::query(
		"INSERT INTO sessions (session_id, file_path, duration, width, height, created_at, is_photo_only) \
		 VALUES (?, ?, ?, ?, ?, ?, ?) \
		 ON CONFLICT(session_id) DO UPDATE SET \
		   file_path = excluded.file_path, \
		   duration  = excluded.duration, \
		   width     = excluded.width, \
		   height    = excluded.height",
	)
	.bind(&s.session_id)
	.bind(s.file_path.to_string_lossy().as_ref())
	.bind(s.duration)
	.bind(s.width as i64)
	.bind(s.height as i64)
	.bind(s.created_at as i64)
	.bind(if s.is_photo_only { 1_i64 } else { 0_i64 })
	.execute(pool)
	.await;
}

/// Remove a session from the DB.
pub async fn delete_session_db(pool: &SqlitePool, session_id: &str) {
	let _ = sqlx::query("DELETE FROM sessions WHERE session_id = ?")
		.bind(session_id)
		.execute(pool)
		.await;
}

/// Load all persisted sessions from DB and insert them into the in-memory store.
/// Video sessions whose file no longer exists on disk are skipped and pruned from the DB.
pub async fn restore_sessions(pool: &SqlitePool, sessions: &SessionStore) {
	#[derive(sqlx::FromRow)]
	struct Row {
		session_id: String,
		file_path: String,
		duration: f64,
		width: i64,
		height: i64,
		created_at: i64,
		is_photo_only: i64,
	}

	let rows: Vec<Row> = sqlx::query_as(
		"SELECT session_id, file_path, duration, width, height, created_at, is_photo_only FROM sessions",
	)
	.fetch_all(pool)
	.await
	.unwrap_or_default();

	let mut stale = Vec::new();
	let mut store = sessions.lock().unwrap();

	for row in rows {
		let file_path = PathBuf::from(&row.file_path);

		// For video sessions, skip if the video file is gone (can't generate GIFs without it).
		if row.is_photo_only == 0 && !file_path.exists() {
			stale.push(row.session_id.clone());
			continue;
		}

		let session = VideoSession {
			session_id: row.session_id.clone(),
			file_path,
			duration: row.duration,
			width: row.width as u32,
			height: row.height as u32,
			created_at: row.created_at as u64,
			uploaded_photos: Vec::new(),
			is_photo_only: row.is_photo_only != 0,
		};

		store.insert(row.session_id, session);
	}

	drop(store);

	// Prune stale entries outside the lock.
	for id in stale {
		delete_session_db(pool, &id).await;
		tracing::info!("Pruned stale session from DB (file missing): {id}");
	}
}
