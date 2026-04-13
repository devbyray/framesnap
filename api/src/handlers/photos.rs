use actix_multipart::Multipart;
use actix_web::{web, HttpResponse, Responder};
use futures_util::TryStreamExt;
use serde::{Deserialize, Serialize};
use std::io::Write;
use std::path::PathBuf;
use uuid::Uuid;

use crate::models::processing::ProcessingOptions;
use crate::models::session::{SessionStore, UploadedPhoto};
use crate::services::ffmpeg::{probe_video, process_image};

const MAX_PHOTO_BYTES: usize = 50 * 1024 * 1024; // 50 MB per photo

// ── Response types ─────────────────────────────────────────────────────────────

#[derive(Serialize)]
pub struct PhotoItem {
	pub id: String,
	pub url: String,
	pub width: u32,
	pub height: u32,
}

#[derive(Serialize)]
pub struct PhotoListResponse {
	pub photos: Vec<PhotoItem>,
}

// ── Request types ──────────────────────────────────────────────────────────────

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportPhotosRequest {
	/// IDs of uploaded photos to include.
	#[serde(default)]
	pub photo_ids: Vec<String>,
	/// Video timestamps to extract and include as frames.
	#[serde(default)]
	pub timestamps: Vec<f64>,
	#[serde(default)]
	pub processing: ProcessingOptions,
}

// ── Handlers ───────────────────────────────────────────────────────────────────

/// `POST /api/session/{id}/photos` — upload one or more images (multipart).
pub async fn upload_photos(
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

	let mut uploaded: Vec<PhotoItem> = Vec::new();

	while let Ok(Some(mut field)) = payload.try_next().await {
		let content_type = field.content_type().map(|m| m.to_string()).unwrap_or_default();
		let is_image = content_type.starts_with("image/");
		if !is_image {
			return HttpResponse::BadRequest().body(format!("Unsupported file type: {content_type}"));
		}

		let mut data: Vec<u8> = Vec::new();
		while let Ok(Some(chunk)) = field.try_next().await {
			data.extend_from_slice(&chunk);
			if data.len() > MAX_PHOTO_BYTES {
				return HttpResponse::PayloadTooLarge()
					.body(format!("Photo exceeds {MAX_PHOTO_BYTES} byte limit"));
			}
		}

		let photo_id = Uuid::new_v4().to_string();
		let ext = match content_type.as_str() {
			"image/png" => "png",
			"image/webp" => "webp",
			_ => "jpg",
		};
		let file_path = PathBuf::from("tmp").join(format!("{session_id}_photo_{photo_id}.{ext}"));

		if let Err(e) = std::fs::File::create(&file_path).and_then(|mut f| f.write_all(&data)) {
			return HttpResponse::InternalServerError()
				.body(format!("Failed to save photo: {e}"));
		}

		// Probe dimensions.
		let (_, width, height) = match probe_video(&file_path).await {
			Ok(v) => v,
			Err(e) => {
				let _ = std::fs::remove_file(&file_path);
				return HttpResponse::UnprocessableEntity()
					.body(format!("Could not probe image: {e}"));
			}
		};

		let photo = UploadedPhoto {
			id: photo_id.clone(),
			file_path: file_path.clone(),
			width,
			height,
		};

		{
			let mut store = sessions.lock().unwrap();
			if let Some(session) = store.get_mut(&session_id) {
				session.uploaded_photos.push(photo);
			}
		}

		uploaded.push(PhotoItem {
			id: photo_id,
			url: format!("/api/session/{session_id}/photos/{}", {
				file_path.file_name().unwrap_or_default().to_string_lossy()
			}),
			width,
			height,
		});
	}

	if uploaded.is_empty() {
		return HttpResponse::BadRequest().body("No photos received");
	}

	HttpResponse::Ok().json(PhotoListResponse { photos: uploaded })
}

/// `GET /api/session/{id}/photos` — list uploaded photos for a session.
pub async fn list_photos(
	path: web::Path<String>,
	sessions: web::Data<SessionStore>,
) -> impl Responder {
	let session_id = path.into_inner();
	let store = sessions.lock().unwrap();
	let Some(session) = store.get(&session_id) else {
		return HttpResponse::NotFound().body("Session not found");
	};

	let photos: Vec<PhotoItem> = session
		.uploaded_photos
		.iter()
		.map(|p| PhotoItem {
			id: p.id.clone(),
			url: format!(
				"/api/session/{session_id}/photos/{}",
				p.file_path.file_name().unwrap_or_default().to_string_lossy()
			),
			width: p.width,
			height: p.height,
		})
		.collect();

	HttpResponse::Ok().json(PhotoListResponse { photos })
}

/// `DELETE /api/session/{id}/photos/{photo_id}` — remove a single uploaded photo.
pub async fn delete_photo(
	path: web::Path<(String, String)>,
	sessions: web::Data<SessionStore>,
) -> impl Responder {
	let (session_id, photo_id) = path.into_inner();
	let mut store = sessions.lock().unwrap();
	let Some(session) = store.get_mut(&session_id) else {
		return HttpResponse::NotFound().body("Session not found");
	};

	let pos = session.uploaded_photos.iter().position(|p| p.id == photo_id);
	let Some(idx) = pos else {
		return HttpResponse::NotFound().body("Photo not found");
	};

	let photo = session.uploaded_photos.remove(idx);
	drop(store);
	let _ = std::fs::remove_file(&photo.file_path);

	HttpResponse::Ok().body("Deleted")
}

/// `POST /api/session/{id}/export-photos` — process photos + frames and return a ZIP.
pub async fn export_photos(
	path: web::Path<String>,
	sessions: web::Data<SessionStore>,
	body: web::Json<ExportPhotosRequest>,
) -> impl Responder {
	let session_id = path.into_inner();
	let ExportPhotosRequest { photo_ids, timestamps, mut processing } = body.into_inner();

	if photo_ids.is_empty() && timestamps.is_empty() {
		return actix_web::Either::Left(
			HttpResponse::BadRequest().body("No photos or timestamps provided"),
		);
	}

	let (session_file, session_width, photos) = {
		let store = sessions.lock().unwrap();
		match store.get(&session_id) {
			None => {
				return actix_web::Either::Left(
					HttpResponse::NotFound().body("Session not found"),
				)
			}
			Some(s) => (s.file_path.clone(), s.width, s.uploaded_photos.clone()),
		}
	};

	// Resolve watermark path if needed.
	if let Some(ref mut wm) = processing.watermark {
		if wm.enabled && wm.image_path.is_none() {
			let wm_path = PathBuf::from("tmp").join(format!("{session_id}_watermark.png"));
			if wm_path.exists() {
				wm.image_path = Some(wm_path);
			}
		}
	}

	let tmp_dir = PathBuf::from("tmp").join(format!("{session_id}_photo_export"));
	if let Err(e) = tokio::fs::create_dir_all(&tmp_dir).await {
		return actix_web::Either::Left(
			HttpResponse::InternalServerError().body(format!("Failed to create tmp dir: {e}")),
		);
	}

	let mut output_files: Vec<PathBuf> = Vec::new();
	let mut idx = 0u32;

	// Process uploaded photos.
	for photo in &photos {
		if !photo_ids.contains(&photo.id) {
			continue;
		}
		idx += 1;
		let out = tmp_dir.join(format!("photo_{idx:04}.png"));
		if let Err(e) = process_image(&photo.file_path, &out, &processing, photo.width).await {
			tracing::warn!("Failed to process photo {}: {e}", photo.id);
			continue;
		}
		output_files.push(out);
	}

	// Extract frames from timestamps.
	for ts in &timestamps {
		idx += 1;
		let out = tmp_dir.join(format!("frame_{idx:04}.png"));
		if let Err(e) = crate::services::ffmpeg::extract_frame(
			&session_file,
			*ts,
			&out,
			&processing,
			session_width,
			session_width,
		)
		.await
		{
			tracing::warn!("Failed to extract frame at {ts}: {e}");
			continue;
		}
		output_files.push(out);
	}

	if output_files.is_empty() {
		let _ = tokio::fs::remove_dir_all(&tmp_dir).await;
		return actix_web::Either::Left(
			HttpResponse::InternalServerError().body("No output files generated"),
		);
	}

	// Build ZIP archive in memory.
	let zip_data = match build_zip(&output_files).await {
		Ok(d) => d,
		Err(e) => {
			let _ = tokio::fs::remove_dir_all(&tmp_dir).await;
			return actix_web::Either::Left(
				HttpResponse::InternalServerError().body(format!("ZIP creation failed: {e}")),
			);
		}
	};

	let _ = tokio::fs::remove_dir_all(&tmp_dir).await;

	actix_web::Either::Right(
		HttpResponse::Ok()
			.content_type("application/zip")
			.insert_header((
				"Content-Disposition",
				"attachment; filename=\"framesnap-photos.zip\"",
			))
			.body(zip_data),
	)
}

async fn build_zip(files: &[PathBuf]) -> anyhow::Result<Vec<u8>> {
	use std::io::Cursor;
	use zip::write::SimpleFileOptions;
	use zip::ZipWriter;

	let buf = Vec::new();
	let cursor = Cursor::new(buf);
	let mut zip = ZipWriter::new(cursor);
	let opts = SimpleFileOptions::default()
		.compression_method(zip::CompressionMethod::Stored);

	for path in files {
		let name = path.file_name().unwrap_or_default().to_string_lossy().to_string();
		let data = tokio::fs::read(path).await?;
		zip.start_file(name, opts)?;
		zip.write_all(&data)?;
	}

	Ok(zip.finish()?.into_inner())
}
