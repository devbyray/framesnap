use actix_web::{web, HttpResponse, Responder};
use serde::Serialize;
use sqlx::SqlitePool;

#[derive(Debug, Serialize, sqlx::FromRow)]
#[serde(rename_all = "camelCase")]
pub struct SessionListItem {
	session_id: String,
	duration: f64,
	width: i64,
	height: i64,
	created_at: i64,
	is_photo_only: i64,
}

pub async fn list_sessions(pool: web::Data<SqlitePool>) -> impl Responder {
	let rows: Vec<SessionListItem> = sqlx::query_as(
		"SELECT session_id, duration, width, height, created_at, is_photo_only \
		 FROM sessions ORDER BY created_at DESC",
	)
	.fetch_all(pool.get_ref())
	.await
	.unwrap_or_default();

	let items: Vec<serde_json::Value> = rows
		.into_iter()
		.map(|s| {
			let thumbnail_url = if s.is_photo_only == 0 {
				Some(format!("/api/frame/{}?t=0", s.session_id))
			} else {
				None
			};
			serde_json::json!({
				"sessionId": s.session_id,
				"duration": s.duration,
				"width": s.width,
				"height": s.height,
				"createdAt": s.created_at,
				"isPhotoOnly": s.is_photo_only != 0,
				"thumbnailUrl": thumbnail_url,
			})
		})
		.collect();

	HttpResponse::Ok().json(items)
}
