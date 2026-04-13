use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// Normalised crop rectangle (all values 0.0–1.0 relative to video dimensions).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CropRect {
	pub x: f64,
	pub y: f64,
	pub width: f64,
	pub height: f64,
}

impl CropRect {
	/// Returns true if this crop rect actually crops anything meaningful.
	pub fn is_meaningful(&self) -> bool {
		self.width > 0.01
			&& self.height > 0.01
			&& (self.x > 0.001
				|| self.y > 0.001
				|| self.width < 0.999
				|| self.height < 0.999)
	}
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "kebab-case")]
pub enum WatermarkPosition {
	TopLeft,
	TopCenter,
	TopRight,
	MiddleLeft,
	Center,
	MiddleRight,
	BottomLeft,
	BottomCenter,
	BottomRight,
}

impl WatermarkPosition {
	/// FFmpeg `drawtext` uses `w`/`h` for video dims, `tw`/`th` for text dims.
	pub fn drawtext_coords(&self, margin: u32) -> (String, String) {
		let m = margin;
		match self {
			Self::TopLeft     => (format!("{m}"),          format!("{m}")),
			Self::TopCenter   => (format!("(w-tw)/2"),     format!("{m}")),
			Self::TopRight    => (format!("w-tw-{m}"),     format!("{m}")),
			Self::MiddleLeft  => (format!("{m}"),          format!("(h-th)/2")),
			Self::Center      => (format!("(w-tw)/2"),     format!("(h-th)/2")),
			Self::MiddleRight => (format!("w-tw-{m}"),     format!("(h-th)/2")),
			Self::BottomLeft  => (format!("{m}"),          format!("h-th-{m}")),
			Self::BottomCenter=> (format!("(w-tw)/2"),     format!("h-th-{m}")),
			Self::BottomRight => (format!("w-tw-{m}"),     format!("h-th-{m}")),
		}
	}

	/// FFmpeg `overlay` uses `W`/`H` for main video, `w`/`h` for overlay dims.
	pub fn overlay_coords(&self, margin: u32) -> (String, String) {
		let m = margin;
		match self {
			Self::TopLeft     => (format!("{m}"),          format!("{m}")),
			Self::TopCenter   => (format!("(W-w)/2"),      format!("{m}")),
			Self::TopRight    => (format!("W-w-{m}"),      format!("{m}")),
			Self::MiddleLeft  => (format!("{m}"),          format!("(H-h)/2")),
			Self::Center      => (format!("(W-w)/2"),      format!("(H-h)/2")),
			Self::MiddleRight => (format!("W-w-{m}"),      format!("(H-h)/2")),
			Self::BottomLeft  => (format!("{m}"),          format!("H-h-{m}")),
			Self::BottomCenter=> (format!("(W-w)/2"),      format!("H-h-{m}")),
			Self::BottomRight => (format!("W-w-{m}"),      format!("H-h-{m}")),
		}
	}
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum WatermarkType {
	Text,
	Image,
}

impl Default for WatermarkType {
	fn default() -> Self { Self::Text }
}

/// Watermark configuration as received from the client.
/// The `image_path` is never sent by the client — it is resolved server-side.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WatermarkOptions {
	pub enabled: bool,
	#[serde(rename = "type")]
	pub wm_type: WatermarkType,
	pub text: Option<String>,
	pub color: Option<String>,
	pub font_size: Option<u32>,
	/// Distance in pixels from the nearest edge(s). Defaults to 10 if absent.
	pub margin: Option<u32>,
	/// PNG watermark size as a percentage of the processed video width (1–100). Defaults to 15.
	pub image_size: Option<u32>,
	/// Background color for the text box (hex, e.g. "#000000"). Defaults to black.
	pub background_color: Option<String>,
	/// Text opacity 0–100. Defaults to 85.
	pub text_opacity: Option<u32>,
	/// Background box opacity 0–100. Defaults to 40.
	pub background_opacity: Option<u32>,
	/// Image watermark opacity 0–100. Defaults to 100 (fully opaque).
	pub image_opacity: Option<u32>,
	#[serde(default)]
	pub position: WatermarkPosition,
	/// Resolved server-side — not deserialised from client JSON.
	#[serde(skip_deserializing)]
	pub image_path: Option<PathBuf>,
}

impl Default for WatermarkPosition {
	fn default() -> Self { Self::BottomRight }
}

impl Default for WatermarkOptions {
	fn default() -> Self {
		Self {
			enabled: false,
			wm_type: WatermarkType::default(),
			text: None,
			color: None,
			font_size: None,
			margin: None,
			image_size: None,
			background_color: None,
			text_opacity: None,
			background_opacity: None,
			image_opacity: None,
			position: WatermarkPosition::default(),
			image_path: None,
		}
	}
}

/// All optional post-processing options attached to export / GIF requests.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct ProcessingOptions {
	pub crop: Option<CropRect>,
	pub max_width: Option<u32>,
	pub watermark: Option<WatermarkOptions>,
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn crop_rect_meaningful_full_frame() {
		let c = CropRect { x: 0.0, y: 0.0, width: 1.0, height: 1.0 };
		assert!(!c.is_meaningful());
	}

	#[test]
	fn crop_rect_meaningful_partial() {
		let c = CropRect { x: 0.1, y: 0.1, width: 0.8, height: 0.8 };
		assert!(c.is_meaningful());
	}

	#[test]
	fn watermark_position_drawtext_bottom_right() {
		let (x, y) = WatermarkPosition::BottomRight.drawtext_coords(10);
		assert_eq!(x, "w-tw-10");
		assert_eq!(y, "h-th-10");
	}

	#[test]
	fn watermark_position_overlay_center() {
		let (x, y) = WatermarkPosition::Center.overlay_coords(10);
		assert_eq!(x, "(W-w)/2");
		assert_eq!(y, "(H-h)/2");
	}
}
