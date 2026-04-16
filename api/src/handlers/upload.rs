use std::time::{SystemTime, UNIX_EPOCH};

use actix_multipart::Multipart;
use actix_web::{web, HttpResponse, Responder};
use futures_util::StreamExt;
use serde::Serialize;
use sqlx::SqlitePool;
use uuid::Uuid;

use crate::db::persist_session;
use crate::models::session::{SessionStore, VideoSession};
use crate::services::ffmpeg::probe_video;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UploadResponse {
	pub session_id: String,
	pub duration: f64,
	pub width: u32,
	pub height: u32,
}

pub async fn upload(
	mut payload: Multipart,
	sessions: web::Data<SessionStore>,
	pool: web::Data<SqlitePool>,
) -> impl Responder {
	let session_id = Uuid::new_v4().to_string();
	let tmp_dir = std::path::PathBuf::from("tmp");
	let _ = tokio::fs::create_dir_all(&tmp_dir).await;

	// Read the first file field from the multipart body.
	while let Some(field) = payload.next().await {
		let mut field = match field {
			Ok(f) => f,
			Err(e) => {
				return HttpResponse::BadRequest().body(format!("Multipart error: {e}"));
			}
		};

		let file_ext = field
			.content_disposition()
			.and_then(|cd| cd.get_filename())
			.and_then(|n| std::path::Path::new(n).extension())
			.and_then(|e| e.to_str())
			.unwrap_or("mp4")
			.to_lowercase();

		let allowed = ["mp4", "mov", "webm", "avi", "mkv"];
		if !allowed.contains(&file_ext.as_str()) {
			return HttpResponse::UnprocessableEntity()
				.body(format!("Unsupported format: {file_ext}"));
		}

		let file_path = tmp_dir.join(format!("{session_id}.{file_ext}"));
		let mut file = match tokio::fs::File::create(&file_path).await {
			Ok(f) => f,
			Err(e) => return HttpResponse::InternalServerError().body(format!("IO error: {e}")),
		};

		use tokio::io::AsyncWriteExt;
		while let Some(chunk) = field.next().await {
			match chunk {
				Ok(bytes) => {
					if let Err(e) = file.write_all(&bytes).await {
						return HttpResponse::InternalServerError().body(format!("Write error: {e}"));
					}
				}
				Err(e) => return HttpResponse::BadRequest().body(format!("Chunk error: {e}")),
			}
		}

		let (duration, width, height) = match probe_video(&file_path).await {
			Ok(meta) => meta,
			Err(e) => {
				let _ = tokio::fs::remove_file(&file_path).await;
				return HttpResponse::UnprocessableEntity()
					.body(format!("Could not probe video: {e}"));
			}
		};

		let created_at = SystemTime::now()
			.duration_since(UNIX_EPOCH)
			.unwrap_or_default()
			.as_secs();

		let session = VideoSession {
			session_id: session_id.clone(),
			file_path,
			duration,
			width,
			height,
			created_at,
			uploaded_photos: Vec::new(),
			is_photo_only: false,
		};

		persist_session(&pool, &session).await;
		sessions.lock().unwrap().insert(session_id.clone(), session);

		return HttpResponse::Ok().json(UploadResponse {
			session_id,
			duration,
			width,
			height,
		});
	}

	HttpResponse::BadRequest().body("No file field found in request")
}
