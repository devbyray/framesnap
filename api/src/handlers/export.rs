use actix_web::{web, HttpResponse, Responder};
use serde::Deserialize;
use std::io::Write;
use std::path::PathBuf;

use crate::models::session::SessionStore;
use crate::services::ffmpeg::extract_frames;

#[derive(Deserialize)]
pub struct ExportRequest {
	pub timestamps: Vec<f64>,
}

pub async fn export(
	path: web::Path<String>,
	body: web::Json<ExportRequest>,
	sessions: web::Data<SessionStore>,
) -> impl Responder {
	let session_id = path.into_inner();
	let timestamps = body.into_inner().timestamps;

	if timestamps.is_empty() {
		return HttpResponse::BadRequest().body("No timestamps provided");
	}

	let file_path = {
		let store = sessions.lock().unwrap();
		match store.get(&session_id) {
			Some(s) => s.file_path.clone(),
			None => return HttpResponse::NotFound().body("Session not found"),
		}
	};

	let frames_dir = PathBuf::from("tmp").join(format!("{session_id}_export"));
	if let Err(e) = tokio::fs::create_dir_all(&frames_dir).await {
		return HttpResponse::InternalServerError().body(format!("Dir error: {e}"));
	}

	let frames = match extract_frames(&file_path, &timestamps, &frames_dir).await {
		Ok(f) => f,
		Err(e) => {
			return HttpResponse::InternalServerError()
				.body(format!("Frame extraction failed: {e}"))
		}
	};

	// Build a ZIP archive in memory.
	let mut zip_buf: Vec<u8> = Vec::new();
	{
		let cursor = std::io::Cursor::new(&mut zip_buf);
		let mut zip = zip::ZipWriter::new(cursor);
		let options = zip::write::SimpleFileOptions::default()
			.compression_method(zip::CompressionMethod::Stored);

		for (ts, frame_path) in &frames {
			let filename = format!("frame_{ts:.3}.png");
			let data = match std::fs::read(frame_path) {
				Ok(d) => d,
				Err(e) => {
					return HttpResponse::InternalServerError()
						.body(format!("Read frame error: {e}"))
				}
			};
			if let Err(e) = zip.start_file(&filename, options) {
				return HttpResponse::InternalServerError().body(format!("ZIP error: {e}"));
			}
			if let Err(e) = zip.write_all(&data) {
				return HttpResponse::InternalServerError().body(format!("ZIP write error: {e}"));
			}
		}

		if let Err(e) = zip.finish() {
			return HttpResponse::InternalServerError().body(format!("ZIP finish error: {e}"));
		}
	}

	// Clean up frame files (not the zip).
	let _ = tokio::fs::remove_dir_all(&frames_dir).await;

	HttpResponse::Ok()
		.content_type("application/zip")
		.append_header(("Content-Disposition", "attachment; filename=\"frames.zip\""))
		.body(zip_buf)
}
