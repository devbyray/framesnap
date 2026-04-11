use actix_web::{HttpResponse, Responder};
use serde::Serialize;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DefaultWatermarkInfo {
	#[serde(rename = "type")]
	pub wm_type: Option<String>,
	pub text: Option<String>,
	pub color: Option<String>,
	pub font_size: Option<u32>,
	pub position: String,
	pub has_image: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SettingsResponse {
	pub watermark_locked: bool,
	pub default_watermark: Option<DefaultWatermarkInfo>,
}

pub async fn get_settings() -> impl Responder {
	let locked = std::env::var("FRAMESNAP_WATERMARK_LOCKED")
		.unwrap_or_default()
		.eq_ignore_ascii_case("true");

	let text = std::env::var("FRAMESNAP_WATERMARK_TEXT").ok();
	let image_path = std::env::var("FRAMESNAP_WATERMARK_IMAGE_PATH").ok();
	let color = std::env::var("FRAMESNAP_WATERMARK_COLOR").ok();
	let font_size = std::env::var("FRAMESNAP_WATERMARK_FONT_SIZE")
		.ok()
		.and_then(|v| v.parse::<u32>().ok());
	let position = std::env::var("FRAMESNAP_WATERMARK_POSITION")
		.unwrap_or_else(|_| "bottom-right".to_string());

	let default_watermark = if text.is_some() || image_path.is_some() {
		let wm_type = if image_path.is_some() {
			Some("image".to_string())
		} else {
			Some("text".to_string())
		};
		Some(DefaultWatermarkInfo {
			wm_type,
			text,
			color,
			font_size,
			position,
			has_image: image_path.is_some(),
		})
	} else {
		None
	};

	HttpResponse::Ok().json(SettingsResponse {
		watermark_locked: locked,
		default_watermark,
	})
}
