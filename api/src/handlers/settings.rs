use actix_web::{web, HttpResponse, Responder};
use serde::{Deserialize, Serialize};
use sqlx::SqlitePool;

// ── response / request types ──────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
#[serde(rename_all = "camelCase")]
pub struct WatermarkDefaults {
	#[serde(rename = "type")]
	pub wm_type: Option<String>,
	pub text: Option<String>,
	pub color: Option<String>,
	pub bg_color: Option<String>,
	pub font_size: Option<i64>,
	pub text_opacity: Option<f64>,
	pub bg_opacity: Option<f64>,
	pub image_opacity: Option<f64>,
	pub position: Option<String>,
	pub margin: Option<i64>,
	pub image_size: Option<i64>,
	pub locked: bool,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct SettingsResponse {
	pub ollama_url: String,
	pub ollama_model: String,
	pub ollama_timeout_secs: u32,
	pub ai_audience_context: String,
	pub watermark: WatermarkDefaults,
}

#[derive(Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct SaveSettingsRequest {
	pub ollama_url: Option<String>,
	pub ollama_model: Option<String>,
	pub ollama_timeout_secs: Option<u32>,
	pub ai_audience_context: Option<String>,
	pub watermark: Option<WatermarkDefaults>,
}

// ── helpers ───────────────────────────────────────────────────────────────────

async fn get_setting(pool: &SqlitePool, key: &str, default: &str) -> String {
	sqlx::query_scalar("SELECT value FROM app_settings WHERE key = ?")
		.bind(key)
		.fetch_optional(pool)
		.await
		.ok()
		.flatten()
		.unwrap_or_else(|| default.to_string())
}

async fn set_setting(pool: &SqlitePool, key: &str, value: &str) {
	let _ = sqlx::query(
		"INSERT INTO app_settings (key, value) VALUES (?, ?) ON CONFLICT(key) DO UPDATE SET value = excluded.value"
	)
	.bind(key)
	.bind(value)
	.execute(pool)
	.await;
}

#[derive(sqlx::FromRow)]
struct WatermarkRow {
	wm_type: Option<String>,
	text: Option<String>,
	color: Option<String>,
	bg_color: Option<String>,
	font_size: Option<i64>,
	text_opacity: Option<f64>,
	bg_opacity: Option<f64>,
	image_opacity: Option<f64>,
	position: Option<String>,
	margin: Option<i64>,
	image_size: Option<i64>,
	locked: i64,
}

async fn read_watermark(pool: &SqlitePool) -> WatermarkDefaults {
	let row: Option<WatermarkRow> = sqlx::query_as(
		"SELECT wm_type, text, color, bg_color, font_size, text_opacity, bg_opacity, image_opacity, position, margin, image_size, locked FROM watermark_defaults WHERE id = 1"
	)
	.fetch_optional(pool)
	.await
	.ok()
	.flatten();

	match row {
		Some(r) => WatermarkDefaults {
			wm_type: r.wm_type,
			text: r.text,
			color: r.color,
			bg_color: r.bg_color,
			font_size: r.font_size,
			text_opacity: r.text_opacity,
			bg_opacity: r.bg_opacity,
			image_opacity: r.image_opacity,
			position: r.position,
			margin: r.margin,
			image_size: r.image_size,
			locked: r.locked != 0,
		},
		None => WatermarkDefaults::default(),
	}
}

// ── handlers ──────────────────────────────────────────────────────────────────

pub async fn get_settings(pool: web::Data<SqlitePool>) -> impl Responder {
	let ollama_url = get_setting(&pool, "ollama_url", "http://localhost:11434").await;
	let ollama_model = get_setting(&pool, "ollama_model", "gemma4:e4b").await;
	let timeout_str = get_setting(&pool, "ollama_timeout_secs", "60").await;
	let ollama_timeout_secs = timeout_str.parse::<u32>().unwrap_or(60);
	let ai_audience_context = get_setting(&pool, "ai_audience_context", "").await;

	let watermark = read_watermark(&pool).await;

	HttpResponse::Ok().json(SettingsResponse {
		ollama_url,
		ollama_model,
		ollama_timeout_secs,
		ai_audience_context,
		watermark,
	})
}

pub async fn save_settings(
	pool: web::Data<SqlitePool>,
	body: web::Json<SaveSettingsRequest>,
) -> impl Responder {
	if let Some(url) = &body.ollama_url {
		set_setting(&pool, "ollama_url", url).await;
	}
	if let Some(model) = &body.ollama_model {
		set_setting(&pool, "ollama_model", model).await;
	}
	if let Some(timeout) = body.ollama_timeout_secs {
		set_setting(&pool, "ollama_timeout_secs", &timeout.to_string()).await;
	}
	if let Some(ctx) = &body.ai_audience_context {
		set_setting(&pool, "ai_audience_context", ctx).await;
	}
	if let Some(wm) = &body.watermark {
		let locked: i64 = if wm.locked { 1 } else { 0 };
		let _ = sqlx::query(
			r#"INSERT INTO watermark_defaults
			   (id, wm_type, text, color, bg_color, font_size, text_opacity, bg_opacity, image_opacity, position, margin, image_size, locked)
			   VALUES (1, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
			   ON CONFLICT(id) DO UPDATE SET
			     wm_type = excluded.wm_type,
			     text = excluded.text,
			     color = excluded.color,
			     bg_color = excluded.bg_color,
			     font_size = excluded.font_size,
			     text_opacity = excluded.text_opacity,
			     bg_opacity = excluded.bg_opacity,
			     image_opacity = excluded.image_opacity,
			     position = excluded.position,
			     margin = excluded.margin,
			     image_size = excluded.image_size,
			     locked = excluded.locked"#,
		)
		.bind(&wm.wm_type)
		.bind(&wm.text)
		.bind(&wm.color)
		.bind(&wm.bg_color)
		.bind(wm.font_size)
		.bind(wm.text_opacity)
		.bind(wm.bg_opacity)
		.bind(wm.image_opacity)
		.bind(&wm.position)
		.bind(wm.margin)
		.bind(wm.image_size)
		.bind(locked)
		.execute(pool.get_ref())
		.await;
	}

	HttpResponse::Ok().json(serde_json::json!({ "ok": true }))
}
