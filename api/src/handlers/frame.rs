use actix_web::{web, HttpResponse, Responder};
use serde::Deserialize;
use std::path::PathBuf;

use crate::models::processing::ProcessingOptions;
use crate::models::session::SessionStore;
use crate::services::ffmpeg::extract_frame;

#[derive(Deserialize)]
pub struct FrameQuery {
	pub t: f64,
}

pub async fn frame(
	path: web::Path<String>,
	query: web::Query<FrameQuery>,
	sessions: web::Data<SessionStore>,
) -> impl Responder {
	let session_id = path.into_inner();
	let timestamp = query.t;

	let (file_path, video_width) = {
		let store = sessions.lock().unwrap();
		match store.get(&session_id) {
			Some(s) => (s.file_path.clone(), s.width),
			None => return HttpResponse::NotFound().body("Session not found"),
		}
	};

	let out_path = PathBuf::from("tmp").join(format!("{session_id}_frame_{timestamp:.3}.png"));

	if !out_path.exists() {
		if let Err(e) = extract_frame(&file_path, timestamp, &out_path, &ProcessingOptions::default(), video_width, video_width).await {
			return HttpResponse::InternalServerError()
				.body(format!("Frame extraction failed: {e}"));
		}
	}

	match tokio::fs::read(&out_path).await {
		Ok(bytes) => HttpResponse::Ok()
			.content_type("image/png")
			.append_header(("Cache-Control", "public, max-age=60"))
			.body(bytes),
		Err(e) => HttpResponse::InternalServerError().body(format!("Read error: {e}")),
	}
}
