use actix_web::{web, HttpResponse, Responder};
use bytes::Bytes;
use futures_util::stream;
use serde::{Deserialize, Serialize};
use sqlx::SqlitePool;
use tokio::sync::mpsc;
use uuid::Uuid;

use crate::models::session::SessionStore;
use crate::services::ffmpeg::{extract_scene_frames, SamplingMode};
use crate::services::ollama::OllamaClient;

// ── types ─────────────────────────────────────────────────────────────────────

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AiStatusResponse {
	pub available: bool,
	pub base_url: String,
	pub model: String,
	pub model_available: bool,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScanRequest {
	pub session_id: String,
	/// Optional free-text description of the target audience or content type.
	/// Falls back to the `ai_audience_context` value stored in the settings DB.
	pub audience_context: Option<String>,
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct ScanResult {
	pub id: String,
	pub timestamp: f64,
	pub score: u8,
	pub description: String,
	pub thumbnail_url: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScanStreamQuery {
	pub session_id: String,
	pub audience_context: Option<String>,
	/// Controls frame-selection strategy: "auto" | "continuous" | "edited"
	/// Defaults to "auto" when absent.
	pub sampling_mode: Option<String>,
}

/// Format a single SSE event as raw bytes.
fn sse_event(event: &str, data: impl Serialize) -> Bytes {
	let json = serde_json::to_string(&data).unwrap_or_else(|_| "{}".into());
	Bytes::from(format!("event: {event}\ndata: {json}\n\n"))
}

// ── handlers ──────────────────────────────────────────────────────────────────

/// `GET /api/ai/status` — check whether Ollama is reachable and the configured
/// model is available locally.
pub async fn ai_status(pool: web::Data<SqlitePool>) -> impl Responder {
	let client = OllamaClient::from_db(&pool).await;
	let available = client.health_check().await;
	let models = if available { client.available_models().await } else { vec![] };

	let base_url: String = sqlx::query_scalar("SELECT value FROM app_settings WHERE key = 'ollama_url'")
		.fetch_optional(pool.get_ref())
		.await
		.ok()
		.flatten()
		.unwrap_or_else(|| "http://localhost:11434".to_string());

	let model: String = sqlx::query_scalar("SELECT value FROM app_settings WHERE key = 'ollama_model'")
		.fetch_optional(pool.get_ref())
		.await
		.ok()
		.flatten()
		.unwrap_or_else(|| "gemma4:e4b".to_string());

	let model_available = models.iter().any(|m| m == &model || m.starts_with(&model));

	HttpResponse::Ok().json(AiStatusResponse {
		available,
		base_url,
		model,
		model_available,
	})
}

/// `POST /api/ai/scan` — extract scene-change frames from the session's video,
/// analyse each with the Ollama vision model, and return ranked proposals.
pub async fn ai_scan(
	pool: web::Data<SqlitePool>,
	sessions: web::Data<SessionStore>,
	body: web::Json<ScanRequest>,
) -> impl Responder {
	// Look up session
	let video_path = {
		let store = sessions.lock().unwrap();
		let session = match store.get(&body.session_id) {
			Some(s) => s.clone(),
			None => {
				return HttpResponse::NotFound()
					.json(serde_json::json!({ "error": "session not found" }))
			}
		};
		if session.is_photo_only || session.file_path.as_os_str().is_empty() {
			return HttpResponse::BadRequest()
				.json(serde_json::json!({ "error": "session has no video file" }));
		}
		session.file_path.clone()
	};

	// Extract scene-change frames (up to 50)
	let scan_dir = std::path::PathBuf::from("tmp").join(format!("scan_{}", body.session_id));
	let frames = match extract_scene_frames(&video_path, &scan_dir, 50, SamplingMode::Auto).await {
		Ok(f) if f.is_empty() => {
			return HttpResponse::Ok().json(serde_json::json!({
				"results": [],
				"message": "No scene changes detected — the video may be very short or static."
			}))
		}
		Ok(f) => f,
		Err(e) => {
			tracing::error!("Scene extraction failed: {e}");
			return HttpResponse::InternalServerError()
				.json(serde_json::json!({ "error": format!("Scene extraction failed: {e}") }));
		}
	};

	// Analyse each frame with Ollama
	let client = OllamaClient::from_db(&pool).await;
	if !client.health_check().await {
		return HttpResponse::ServiceUnavailable()
			.json(serde_json::json!({ "error": "Ollama is not reachable" }));
	}

	// Resolve audience context: request body takes priority, then DB default
	let audience_context: Option<String> = match body.audience_context.as_deref().filter(|s| !s.trim().is_empty()) {
		Some(ctx) => Some(ctx.to_string()),
		None => sqlx::query_scalar("SELECT value FROM app_settings WHERE key = 'ai_audience_context'")
			.fetch_optional(pool.get_ref())
			.await
			.ok()
			.flatten()
			.filter(|s: &String| !s.trim().is_empty()),
	};

	let session_id = body.session_id.clone();
	let mut results: Vec<ScanResult> = Vec::new();

	for (timestamp, frame_path) in &frames {
		match client.analyze_frame(frame_path, audience_context.as_deref()).await {
			Ok(analysis) => {
				// Move the frame file to a stable tmp name so the frontend can fetch it
				let thumb_name = format!("{}_scan_{}.jpg", session_id, Uuid::new_v4());
				let thumb_path = std::path::PathBuf::from("tmp").join(&thumb_name);
				let _ = tokio::fs::rename(frame_path, &thumb_path).await;

				results.push(ScanResult {
					id: Uuid::new_v4().to_string(),
					timestamp: *timestamp,
					score: analysis.score,
					description: analysis.description,
					thumbnail_url: format!("/tmp/{}", thumb_name),
				});
			}
			Err(e) => {
				tracing::warn!("Failed to analyse frame at {timestamp:.2}s: {e}");
			}
		}
	}

	// Sort by score descending
	results.sort_by(|a, b| b.score.cmp(&a.score));

	// Clean up temp scan dir
	let _ = tokio::fs::remove_dir_all(&scan_dir).await;

	HttpResponse::Ok().json(serde_json::json!({ "results": results }))
}

/// `GET /api/ai/scan/stream?sessionId=…&audienceContext=…`
///
/// Server-Sent Events version of the AI scan.  Each frame analysis is sent
/// as it completes so the client sees progress immediately — no more waiting
/// for the entire scan to finish before getting a response.
///
/// Events:
///  • `start`      — `{ total: n }` — how many frames will be analysed
///  • `frame`      — `{ index, total, result: ScanResult }` — one frame done
///  • `skip`       — `{ index, total }` — frame analysed but failed
///  • `complete`   — `{ count: n }` — all frames done (stream ends)
///  • `scan_error` — `{ error: "…" }` — fatal error (stream ends)
pub async fn ai_scan_stream(
	pool: web::Data<SqlitePool>,
	sessions: web::Data<SessionStore>,
	query: web::Query<ScanStreamQuery>,
) -> HttpResponse {
	let (tx, rx) = mpsc::unbounded_channel::<Bytes>();

	let session_id = query.session_id.clone();
	let audience_context_input = query.audience_context.clone();
	let sampling_mode = SamplingMode::from_str(
		query.sampling_mode.as_deref().unwrap_or("auto"),
	);

	tokio::spawn({
		let pool = pool.clone();
		let sessions = sessions.clone();
		async move {
			// Look up session
			let video_path = {
				let store = sessions.lock().unwrap();
				match store.get(&session_id) {
					Some(s) if !s.is_photo_only && !s.file_path.as_os_str().is_empty() => {
						s.file_path.clone()
					}
					Some(_) => {
						let _ = tx.send(sse_event("scan_error", serde_json::json!({ "error": "session has no video file" })));
						return;
					}
					None => {
						let _ = tx.send(sse_event("scan_error", serde_json::json!({ "error": "session not found" })));
						return;
					}
				}
			};

			// Extract up to 20 candidate frames using the requested sampling mode
			let scan_dir = std::path::PathBuf::from("tmp").join(format!("scan_{session_id}"));
			let frames = match extract_scene_frames(&video_path, &scan_dir, 20, sampling_mode).await {
				Ok(f) if f.is_empty() => {
					let _ = tx.send(sse_event("complete", serde_json::json!({ "count": 0, "message": "No scene changes detected" })));
					return;
				}
				Ok(f) => f,
				Err(e) => {
					let _ = tx.send(sse_event("scan_error", serde_json::json!({ "error": format!("Scene extraction failed: {e}") })));
					return;
				}
			};

			let total = frames.len();
			let _ = tx.send(sse_event("start", serde_json::json!({ "total": total })));

			// Resolve audience context: request query takes priority, then DB default
			let audience_context: Option<String> = match audience_context_input
				.as_deref()
				.filter(|s| !s.trim().is_empty())
			{
				Some(ctx) => Some(ctx.to_string()),
				None => sqlx::query_scalar("SELECT value FROM app_settings WHERE key = 'ai_audience_context'")
					.fetch_optional(pool.get_ref())
					.await
					.ok()
					.flatten()
					.filter(|s: &String| !s.trim().is_empty()),
			};

			let client = OllamaClient::from_db(&pool).await;
			if !client.health_check().await {
				let _ = tx.send(sse_event("scan_error", serde_json::json!({ "error": "Ollama is not reachable" })));
				return;
			}

			for (index, (timestamp, frame_path)) in frames.iter().enumerate() {
				match client.analyze_frame(frame_path, audience_context.as_deref()).await {
					Ok(analysis) => {
						let thumb_name = format!("{session_id}_scan_{}.jpg", Uuid::new_v4());
						let thumb_path = std::path::PathBuf::from("tmp").join(&thumb_name);
						let _ = tokio::fs::rename(frame_path, &thumb_path).await;

						let _ = tx.send(sse_event("frame", serde_json::json!({
							"index": index + 1,
							"total": total,
							"result": {
								"id": Uuid::new_v4().to_string(),
								"timestamp": timestamp,
								"score": analysis.score,
								"description": analysis.description,
								"thumbnailUrl": format!("/api/tmp/{thumb_name}"),
							}
						})));
					}
					Err(e) => {
						tracing::warn!("Failed to analyse frame at {timestamp:.2}s: {e}");
						let _ = tx.send(sse_event("skip", serde_json::json!({ "index": index + 1, "total": total })));
					}
				}
			}

			let _ = tokio::fs::remove_dir_all(&scan_dir).await;
			let _ = tx.send(sse_event("complete", serde_json::json!({ "count": total })));
		}
	});

	// Wrap the channel receiver as a Stream for actix-web streaming response
	let sse_stream = Box::pin(stream::unfold(rx, |mut rx| async move {
		rx.recv().await.map(|b| (Ok::<_, actix_web::Error>(b), rx))
	}));

	HttpResponse::Ok()
		.content_type("text/event-stream; charset=utf-8")
		.insert_header(("Cache-Control", "no-cache"))
		.insert_header(("X-Accel-Buffering", "no"))
		.streaming(sse_stream)
}
