use actix_web::{web, HttpResponse, Responder};
use sqlx::SqlitePool;

use crate::db::delete_session_db;
use crate::models::session::SessionStore;

pub async fn delete_session(
	path: web::Path<String>,
	sessions: web::Data<SessionStore>,
	pool: web::Data<SqlitePool>,
) -> impl Responder {
	let session_id = path.into_inner();

	let session = {
		let mut store = sessions.lock().unwrap();
		store.remove(&session_id)
	};

	delete_session_db(&pool, &session_id).await;

	match session {
		Some(s) => {
			// Remove the uploaded video file.
			let _ = tokio::fs::remove_file(&s.file_path).await;
			// Remove any cached thumbnails and frame previews.
			let prefix = format!("tmp/{session_id}");
			cleanup_prefixed_files(&prefix).await;
			HttpResponse::NoContent().finish()
		}
		None => HttpResponse::NotFound().body("Session not found"),
	}
}

async fn cleanup_prefixed_files(prefix: &str) {
	let mut dir = match tokio::fs::read_dir("tmp").await {
		Ok(d) => d,
		Err(_) => return,
	};
	while let Ok(Some(entry)) = dir.next_entry().await {
		let name = entry.file_name();
		let name_str = name.to_string_lossy();
		if name_str.starts_with(prefix.trim_start_matches("tmp/")) {
			let _ = tokio::fs::remove_file(entry.path()).await;
		}
	}
}
