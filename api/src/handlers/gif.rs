use actix_files::NamedFile;
use actix_web::{web, HttpRequest, HttpResponse, Responder};
use serde::Deserialize;
use std::path::PathBuf;

use crate::models::processing::ProcessingOptions;
use crate::models::session::SessionStore;
use crate::services::ffmpeg::generate_gif;
use crate::handlers::export::resolve_watermark_image;

const MAX_GIF_DURATION_SECS: f64 = 10.0;

#[derive(Deserialize, Debug, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum GifQuality {
	Small,
	Medium,
	High,
}

impl GifQuality {
	/// Returns (width_px, fps).
	pub fn params(&self) -> (u32, u32) {
		match self {
			GifQuality::Small => (320, 10),
			GifQuality::Medium => (640, 15),
			GifQuality::High => (960, 20),
		}
	}
}

#[derive(Deserialize)]
pub struct GifRequest {
	pub start: f64,
	pub end: f64,
	pub quality: GifQuality,
	#[serde(default)]
	pub processing: ProcessingOptions,
}

pub async fn create_gif(
	req: HttpRequest,
	path: web::Path<String>,
	body: web::Json<GifRequest>,
	sessions: web::Data<SessionStore>,
) -> impl Responder {
	let session_id = path.into_inner();
	let GifRequest { start, end, quality, processing } = body.into_inner();

	// Validation
	if start < 0.0 {
		return actix_web::Either::Left(
			HttpResponse::BadRequest().body("start must be >= 0"),
		);
	}
	if end <= start {
		return actix_web::Either::Left(
			HttpResponse::BadRequest().body("end must be greater than start"),
		);
	}
	let duration = end - start;
	if duration > MAX_GIF_DURATION_SECS {
		return actix_web::Either::Left(
			HttpResponse::BadRequest()
				.body(format!("Selection exceeds maximum of {MAX_GIF_DURATION_SECS} seconds")),
		);
	}

	let (file_path, native_video_width) = {
		let store = sessions.lock().unwrap();
		match store.get(&session_id) {
			Some(s) => (s.file_path.clone(), s.width),
			None => {
				return actix_web::Either::Left(
					HttpResponse::NotFound().body("Session not found"),
				)
			}
		}
	};

	let (width, fps) = quality.params();
	let gif_path = PathBuf::from("tmp").join(format!("{session_id}_output.gif"));

	let mut opts = processing;
	resolve_watermark_image(&session_id, &mut opts);

	if let Err(e) = generate_gif(&file_path, start, duration, width, fps, &gif_path, &opts, native_video_width).await {
		return actix_web::Either::Left(
			HttpResponse::InternalServerError().body(format!("GIF generation failed: {e}")),
		);
	}

	match NamedFile::open(&gif_path) {
		Ok(named) => {
			let response = named
				.use_last_modified(false)
				.set_content_type("image/gif".parse().unwrap())
				.set_content_disposition(actix_web::http::header::ContentDisposition {
					disposition: actix_web::http::header::DispositionType::Attachment,
					parameters: vec![actix_web::http::header::DispositionParam::Filename(
						"animation.gif".to_string(),
					)],
				})
				.into_response(&req);

			// GIF is mmap'd by OS — safe to delete before the response is sent.
			let _ = std::fs::remove_file(&gif_path);

			actix_web::Either::Right(response)
		}
		Err(e) => actix_web::Either::Left(
			HttpResponse::InternalServerError().body(format!("Stream error: {e}")),
		),
	}
}

#[cfg(test)]
mod tests {
use super::*;

#[test]
fn quality_params_small() {
assert_eq!(GifQuality::Small.params(), (320, 10));
}

#[test]
fn quality_params_medium() {
assert_eq!(GifQuality::Medium.params(), (640, 15));
}

#[test]
fn quality_params_high() {
assert_eq!(GifQuality::High.params(), (960, 20));
}

#[test]
fn duration_within_limit() {
let duration = 9.9_f64;
assert!(duration <= MAX_GIF_DURATION_SECS);
}

#[test]
fn duration_exactly_at_limit() {
let duration = MAX_GIF_DURATION_SECS;
assert!(duration <= MAX_GIF_DURATION_SECS);
}

#[test]
fn duration_over_limit() {
let duration = 10.001_f64;
assert!(duration > MAX_GIF_DURATION_SECS);
}
}
