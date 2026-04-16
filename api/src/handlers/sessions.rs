use actix_web::{web, HttpResponse, Responder};
use serde::Serialize;
use sqlx::SqlitePool;
use std::path::PathBuf;

#[derive(Debug, sqlx::FromRow)]
struct SessionRow {
	session_id: String,
	file_path: String,
	duration: f64,
	width: i64,
	height: i64,
	created_at: i64,
	is_photo_only: i64,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct SessionListItem {
	session_id: String,
	duration: f64,
	width: i64,
	height: i64,
	created_at: i64,
	is_photo_only: bool,
	thumbnail_url: Option<String>,
}

pub async fn list_sessions(pool: web::Data<SqlitePool>) -> impl Responder {
	let rows: Vec<SessionRow> = sqlx::query_as(
		"SELECT session_id, file_path, duration, width, height, created_at, is_photo_only \
		 FROM sessions ORDER BY created_at DESC",
	)
	.fetch_all(pool.get_ref())
	.await
	.unwrap_or_default();

	let items: Vec<SessionListItem> = rows
		.into_iter()
		.filter(|row| {
			// Skip video sessions whose file is no longer on disk — they can't
			// be used and would show as 404 when opened.
			if row.is_photo_only == 0 {
				PathBuf::from(&row.file_path).exists()
			} else {
				true
			}
		})
		.map(|s| {
			let thumbnail_url = if s.is_photo_only == 0 {
				Some(format!("/api/frame/{}?t=0", s.session_id))
			} else {
				None
			};
			SessionListItem {
				session_id: s.session_id,
				duration: s.duration,
				width: s.width,
				height: s.height,
				created_at: s.created_at,
				is_photo_only: s.is_photo_only != 0,
				thumbnail_url,
			}
		})
		.collect();

	HttpResponse::Ok().json(items)
}
