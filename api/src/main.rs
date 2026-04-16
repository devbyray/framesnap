mod db;
mod handlers;
mod models;
mod services;

use actix_cors::Cors;
use actix_web::{middleware, web, App, HttpServer};
use models::session::new_session_store;
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tokio::time;

// 30 days — long enough to be useful across work sessions.
// Override with FRAMESNAP_SESSION_TTL_SECS environment variable.
const DEFAULT_SESSION_TTL_SECS: u64 = 30 * 24 * 3600;

#[tokio::main]
async fn main() -> std::io::Result<()> {
	tracing_subscriber::fmt()
		.with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
		.init();

	let pool = db::init_pool()
		.await
		.expect("Failed to initialise SQLite database");
	tracing::info!("SQLite database ready at {}", db::db_path().display());

	let sessions = new_session_store();

	// Restore sessions that survived a server restart.
	db::restore_sessions(&pool, &sessions).await;
	tracing::info!(
		"Restored {} session(s) from DB",
		sessions.lock().unwrap().len()
	);

	let sessions_for_cleanup = sessions.clone();
	let pool_for_cleanup = pool.clone();

	let session_ttl_secs: u64 = std::env::var("FRAMESNAP_SESSION_TTL_SECS")
		.ok()
		.and_then(|v| v.parse().ok())
		.unwrap_or(DEFAULT_SESSION_TTL_SECS);
	tracing::info!("Session TTL: {} seconds ({} days)", session_ttl_secs, session_ttl_secs / 86400);

	// Background TTL cleanup task.
	tokio::spawn(async move {
		let mut interval = time::interval(Duration::from_secs(300)); // every 5 min
		loop {
			interval.tick().await;
			let now = SystemTime::now()
				.duration_since(UNIX_EPOCH)
				.unwrap_or_default()
				.as_secs();

			let expired: Vec<_> = {
				let store = sessions_for_cleanup.lock().unwrap();
				store
					.values()
					.filter(|s| now.saturating_sub(s.created_at) > session_ttl_secs)
					.map(|s| (s.session_id.clone(), s.file_path.clone()))
					.collect()
			};

			for (id, path) in expired {
				// Delete from DB first so that even if file removal fails, the
				// session won't appear in the list (avoiding the "visible in list
				// but 404 on open" inconsistency).
				db::delete_session_db(&pool_for_cleanup, &id).await;
				sessions_for_cleanup.lock().unwrap().remove(&id);

				let _ = tokio::fs::remove_file(&path).await;
				let prefix = id.to_string();
				if let Ok(mut dir) = tokio::fs::read_dir("tmp").await {
					while let Ok(Some(entry)) = dir.next_entry().await {
						if entry.file_name().to_string_lossy().starts_with(&prefix) {
							let _ = tokio::fs::remove_file(entry.path()).await;
						}
					}
				}
				tracing::info!("TTL-cleaned session {id}");
			}
		}
	});

	let max_upload_bytes: usize = std::env::var("FRAMESNAP_MAX_UPLOAD_BYTES")
		.ok()
		.and_then(|v| v.parse().ok())
		.unwrap_or(4 * 1024 * 1024 * 1024); // 4 GB default

	tracing::info!("Max upload size: {} bytes", max_upload_bytes);

	let _ = tokio::fs::create_dir_all("tmp").await;

	tracing::info!("Starting server on http://0.0.0.0:8080");

	let pool_data = web::Data::new(pool);

	HttpServer::new(move || {
		let cors = Cors::default()
			.allow_any_origin()
			.allow_any_method()
			.allow_any_header()
			.max_age(3600);

		App::new()
			.wrap(cors)
			.wrap(middleware::Logger::default())
			.app_data(web::Data::new(sessions.clone()))
			.app_data(pool_data.clone())
			// Configurable upload limit via FRAMESNAP_MAX_UPLOAD_BYTES env var.
			.app_data(web::PayloadConfig::default().limit(max_upload_bytes))
			// 1 MB limit for JSON bodies (export timestamps list)
			.app_data(web::JsonConfig::default().limit(1_048_576))
			.route("/api/upload", web::post().to(handlers::upload::upload))
			.route(
				"/api/stream/{session_id}",
				web::get().to(handlers::stream::stream),
			)
			.route(
				"/api/thumbnails/{session_id}",
				web::get().to(handlers::thumbnails::thumbnails),
			)
			.route(
				"/api/frame/{session_id}",
				web::get().to(handlers::frame::frame),
			)
			.route(
				"/api/export/{session_id}",
				web::post().to(handlers::export::export),
			)
			.route(
				"/api/gif/{session_id}",
				web::post().to(handlers::gif::create_gif),
			)
			.route(
				"/api/session/{session_id}",
				web::delete().to(handlers::cleanup::delete_session),
			)
			.route("/api/settings", web::get().to(handlers::settings::get_settings))
			.route("/api/settings", web::put().to(handlers::settings::save_settings))
			.route("/api/sessions", web::get().to(handlers::sessions::list_sessions))
			.route("/api/photo-session", web::post().to(handlers::photo_session::create_photo_session))
			.route("/api/ai/status", web::get().to(handlers::ai::ai_status))
			.route("/api/ai/scan", web::post().to(handlers::ai::ai_scan))
			.route("/api/ai/scan/stream", web::get().to(handlers::ai::ai_scan_stream))
			// Serve scan thumbnail files produced by the AI scan
			.service(actix_files::Files::new("/api/tmp", "tmp").prefer_utf8(true))
			.route(
				"/api/session/{session_id}/watermark",
				web::post().to(handlers::watermark::upload_watermark),
			)
			.route(
				"/api/session/{session_id}/proposals",
				web::get().to(handlers::session_state::get_proposals),
			)
			.route(
				"/api/session/{session_id}/proposals",
				web::put().to(handlers::session_state::save_proposals),
			)
			.route(
				"/api/session/{session_id}/proposals",
				web::delete().to(handlers::session_state::delete_proposals),
			)
			.route(
				"/api/session/{session_id}/gif-slots",
				web::get().to(handlers::session_state::get_gif_slots),
			)
			.route(
				"/api/session/{session_id}/gif-slots",
				web::put().to(handlers::session_state::save_gif_slots),
			)
			.route(
				"/api/session/{session_id}/gif-slots/{slot_id}",
				web::delete().to(handlers::session_state::delete_gif_slot),
			)
			.route(
				"/api/session/{session_id}/photos",
				web::post().to(handlers::photos::upload_photos),
			)
			.route(
				"/api/session/{session_id}/photos",
				web::get().to(handlers::photos::list_photos),
			)
			.route(
				"/api/session/{session_id}/photos/{photo_id}",
				web::delete().to(handlers::photos::delete_photo),
			)
			.route(
				"/api/session/{session_id}/export-photos",
				web::post().to(handlers::photos::export_photos),
			)
	})
	.bind("0.0.0.0:8080")?
	.run()
	.await
}

