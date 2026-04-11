use actix_multipart::Multipart;
use actix_web::{web, HttpResponse, Responder};
use futures_util::TryStreamExt;
use std::path::PathBuf;
use std::io::Write;

use crate::models::session::SessionStore;

const MAX_WATERMARK_BYTES: usize = 5 * 1024 * 1024; // 5 MB

pub async fn upload_watermark(
	path: web::Path<String>,
	sessions: web::Data<SessionStore>,
	mut payload: Multipart,
) -> impl Responder {
	let session_id = path.into_inner();

	// Verify session exists.
	{
		let store = sessions.lock().unwrap();
		if !store.contains_key(&session_id) {
			return HttpResponse::NotFound().body("Session not found");
		}
	}

	while let Ok(Some(mut field)) = payload.try_next().await {
		let content_type = field.content_type().map(|m| m.to_string()).unwrap_or_default();
		if content_type != "image/png" {
			return HttpResponse::BadRequest().body("Only PNG images are accepted");
		}

		let mut data: Vec<u8> = Vec::new();
		while let Ok(Some(chunk)) = field.try_next().await {
			data.extend_from_slice(&chunk);
			if data.len() > MAX_WATERMARK_BYTES {
				return HttpResponse::PayloadTooLarge()
					.body(format!("Watermark image exceeds {MAX_WATERMARK_BYTES} bytes limit"));
			}
		}

		// Basic PNG header check (‰PNG).
		if data.len() < 8 || &data[0..4] != b"\x89PNG" {
			return HttpResponse::BadRequest().body("Invalid PNG file");
		}

		let out_path = PathBuf::from("tmp").join(format!("{session_id}_watermark.png"));
		match std::fs::File::create(&out_path).and_then(|mut f| f.write_all(&data)) {
			Ok(_) => return HttpResponse::Ok().body("Watermark uploaded"),
			Err(e) => {
				return HttpResponse::InternalServerError()
					.body(format!("Failed to save watermark: {e}"))
			}
		}
	}

	HttpResponse::BadRequest().body("No file received")
}
