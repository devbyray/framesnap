use actix_files::NamedFile;
use actix_web::{web, HttpRequest, HttpResponse, Responder};
use serde::Deserialize;
use std::io::Write;
use std::path::PathBuf;

use crate::models::processing::ProcessingOptions;
use crate::models::session::SessionStore;
use crate::services::ffmpeg::extract_frames;

#[derive(Deserialize)]
pub struct ExportRequest {
	pub timestamps: Vec<f64>,
	#[serde(default)]
	pub processing: ProcessingOptions,
}

pub async fn export(
	req: HttpRequest,
	path: web::Path<String>,
	body: web::Json<ExportRequest>,
	sessions: web::Data<SessionStore>,
) -> impl Responder {
	let session_id = path.into_inner();
	let ExportRequest { timestamps, processing } = body.into_inner();

	if timestamps.is_empty() {
		return actix_web::Either::Left(HttpResponse::BadRequest().body("No timestamps provided"));
	}

	let (file_path, video_width) = {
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

	// Resolve watermark image path server-side (user upload or env default).
	let mut opts = processing;
	resolve_watermark_image(&session_id, &mut opts);

	// Compute the effective output width (after any max_width clamping) so
	// the watermark pixel size is calculated against the actual output dimensions.
	let effective_width = if let Some(mw) = opts.max_width {
		video_width.min(mw)
	} else {
		video_width
	};

	let frames_dir = PathBuf::from("tmp").join(format!("{session_id}_export"));
	if let Err(e) = tokio::fs::create_dir_all(&frames_dir).await {
		return actix_web::Either::Left(
			HttpResponse::InternalServerError().body(format!("Dir error: {e}")),
		);
	}

	let frames = match extract_frames(&file_path, &timestamps, &frames_dir, &opts, effective_width, video_width).await {
		Ok(f) => f,
		Err(e) => {
			return actix_web::Either::Left(
				HttpResponse::InternalServerError()
					.body(format!("Frame extraction failed: {e}")),
			)
		}
	};

	// Write ZIP to a temp file on disk — avoids loading all frames into RAM.
	let zip_path = PathBuf::from("tmp").join(format!("{session_id}_export.zip"));
	let result: std::io::Result<()> = (|| {
		let file = std::fs::File::create(&zip_path)?;
		let mut zip = zip::ZipWriter::new(file);
		let options = zip::write::SimpleFileOptions::default()
			.compression_method(zip::CompressionMethod::Stored);

		for (ts, frame_path) in &frames {
			let filename = format!("frame_{ts:.3}.png");
			zip.start_file(&filename, options)
				.map_err(|e| std::io::Error::other(e.to_string()))?;
			let data = std::fs::read(frame_path)?;
			zip.write_all(&data)?;
		}
		zip.finish()
			.map_err(|e| std::io::Error::other(e.to_string()))?;
		Ok(())
	})();

	// Clean up frame PNGs regardless of ZIP outcome.
	let _ = tokio::fs::remove_dir_all(&frames_dir).await;

	if let Err(e) = result {
		let _ = tokio::fs::remove_file(&zip_path).await;
		return actix_web::Either::Left(
			HttpResponse::InternalServerError().body(format!("ZIP error: {e}")),
		);
	}

	// Stream the ZIP file from disk, then delete after serving.
	match NamedFile::open(&zip_path) {
		Ok(named) => {
			let response = named
				.use_last_modified(false)
				.set_content_disposition(actix_web::http::header::ContentDisposition {
					disposition: actix_web::http::header::DispositionType::Attachment,
					parameters: vec![actix_web::http::header::DispositionParam::Filename(
						"frames.zip".to_string(),
					)],
				})
				.into_response(&req);

			// Best-effort delete after the response is built (file is already mmap'd by OS).
			let _ = std::fs::remove_file(&zip_path);

			actix_web::Either::Right(response)
		}
		Err(e) => actix_web::Either::Left(
			HttpResponse::InternalServerError().body(format!("Stream error: {e}")),
		),
	}
}

/// Resolve the watermark image path: prefer session-uploaded PNG,
/// fall back to `FRAMESNAP_WATERMARK_IMAGE_PATH` env var.
pub fn resolve_watermark_image(session_id: &str, opts: &mut ProcessingOptions) {
	use crate::models::processing::WatermarkType;
	if let Some(ref mut wm) = opts.watermark {
		if wm.enabled && wm.wm_type == WatermarkType::Image && wm.image_path.is_none() {
			let session_wm = PathBuf::from("tmp").join(format!("{session_id}_watermark.png"));
			if session_wm.exists() {
				wm.image_path = Some(session_wm);
			} else if let Ok(env_path) = std::env::var("FRAMESNAP_WATERMARK_IMAGE_PATH") {
				let p = PathBuf::from(env_path);
				if p.exists() {
					wm.image_path = Some(p);
				}
			}
		}
	}
}
