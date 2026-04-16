use actix_web::{web, HttpResponse, Responder};
use serde::Serialize;
use sqlx::SqlitePool;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};
use uuid::Uuid;

use crate::db::persist_session;
use crate::models::session::{SessionStore, VideoSession};

#[derive(Serialize)]
pub struct PhotoSessionResponse {
	pub session_id: String,
}

/// `POST /api/photo-session` — create a photo-only session (no video file required).
pub async fn create_photo_session(
	sessions: web::Data<SessionStore>,
	pool: web::Data<SqlitePool>,
) -> impl Responder {
	let session_id = Uuid::new_v4().to_string();
	let created_at = SystemTime::now()
		.duration_since(UNIX_EPOCH)
		.unwrap_or_default()
		.as_secs();

	let session = VideoSession {
		session_id: session_id.clone(),
		file_path: PathBuf::new(), // no video
		duration: 0.0,
		width: 0,
		height: 0,
		created_at,
		uploaded_photos: Vec::new(),
		is_photo_only: true,
	};

	persist_session(&pool, &session).await;
	sessions.lock().unwrap().insert(session_id.clone(), session);

	HttpResponse::Ok().json(PhotoSessionResponse { session_id })
}
