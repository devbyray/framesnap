use actix_web::{web, HttpResponse, Responder};
use std::path::PathBuf;

use crate::models::session::SessionStore;
use crate::services::ffmpeg::generate_thumbnail_strip;

pub async fn thumbnails(
	path: web::Path<String>,
	sessions: web::Data<SessionStore>,
) -> impl Responder {
	let session_id = path.into_inner();
	let (file_path, duration) = {
		let store = sessions.lock().unwrap();
		match store.get(&session_id) {
			Some(s) => (s.file_path.clone(), s.duration),
			None => return HttpResponse::NotFound().body("Session not found"),
		}
	};

	let strip_path = PathBuf::from("tmp").join(format!("{session_id}_strip.webp"));

	if !strip_path.exists() {
		if let Err(e) = generate_thumbnail_strip(&file_path, &strip_path, duration).await {
			return HttpResponse::InternalServerError()
				.body(format!("Thumbnail generation failed: {e}"));
		}
	}

	match tokio::fs::read(&strip_path).await {
		Ok(bytes) => HttpResponse::Ok()
			.content_type("image/webp")
			.append_header(("Cache-Control", "public, max-age=3600"))
			.body(bytes),
		Err(e) => HttpResponse::InternalServerError().body(format!("Read error: {e}")),
	}
}
