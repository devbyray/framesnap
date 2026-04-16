use anyhow::Result;
use sqlx::{SqlitePool, sqlite::SqliteConnectOptions};
use std::{path::PathBuf, str::FromStr};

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
