use std::path::Path;
use std::process::Stdio;
use anyhow::{anyhow, Result};
use tokio::process::Command;

use crate::models::processing::{ProcessingOptions, WatermarkType};

// ── Filter chain helpers ──────────────────────────────────────────────────────

/// Builds the video filter chain that applies crop, max-width scaling, and an
/// optional text watermark.  Returns `(extra_input, filter_flag, filter_value)`
/// where `extra_input` is an optional path to a watermark PNG that should be
/// passed as a second `-i` to FFmpeg, `filter_flag` is either `"-vf"` or
/// `"-filter_complex"`, and `filter_value` is the filter string.
///
/// `effective_video_width` is the output width after all processing (used to
/// compute image watermark px size and to scale font/margin proportionally).
/// `native_video_width` is the original session video width — used to convert
/// native-pixel font_size/margin values to the effective output scale.
pub fn build_video_filters(
	opts: &ProcessingOptions,
	mid_filters: &str, // injected between scale and watermark (e.g., "fps=1/2" for GIF)
	effective_video_width: u32, // output width used to compute watermark px size
	native_video_width: u32,    // original video width for scaling font/margin
) -> (Option<std::path::PathBuf>, &'static str, String) {
	let mut parts: Vec<String> = Vec::new();

	// 1. Crop (user-selected region, normalised 0–1)
	if let Some(crop) = &opts.crop {
		if crop.is_meaningful() {
			parts.push(format!(
				"crop=iw*{:.6}:ih*{:.6}:iw*{:.6}:ih*{:.6}",
				crop.width, crop.height, crop.x, crop.y
			));
		}
	}

	// 2. Max-width scale (lanczos, preserve aspect, round to even)
	if let Some(mw) = opts.max_width {
		parts.push(format!("scale='min(iw,{mw}):-2':flags=lanczos"));
	}

	// 3. Mid-filters (e.g., fps + GIF scale/crop injected by generate_gif)
	if !mid_filters.is_empty() {
		parts.push(mid_filters.to_string());
	}

	let base = parts.join(",");

	// 4. Watermark
	match &opts.watermark {
		Some(wm) if wm.enabled => match wm.wm_type {
			WatermarkType::Text => {
				let text = wm.text.as_deref().unwrap_or("Framesnap");
				let color = wm.color.as_deref().unwrap_or("white");
				let size = wm.font_size.unwrap_or(24);
				let margin = wm.margin.unwrap_or(10);
				let bg_color = wm.background_color.as_deref().unwrap_or("#000000");
				let text_op = wm.text_opacity.unwrap_or(85) as f64 / 100.0;
				let bg_op = wm.background_opacity.unwrap_or(40) as f64 / 100.0;
				// Scale font_size and margin proportionally when effective output width
				// is smaller than the native video width (e.g. for GIF exports).
				let scale = if native_video_width > 0 {
					effective_video_width as f64 / native_video_width as f64
				} else {
					1.0
				};
				let scaled_size = ((size as f64 * scale).round() as u32).max(1);
				let scaled_margin = ((margin as f64 * scale).round() as u32).max(1);
				let (x, y) = wm.position.drawtext_coords(scaled_margin);
				// Escape single-quotes and colons that would break the filter string.
				let esc = text.replace('\'', "\u{2019}").replace(':', "-");
				let dt = format!(
					"drawtext=text='{esc}':fontcolor={color}@{text_op:.2}:\
					 fontsize={scaled_size}:x={x}:y={y}:\
					 box=1:boxcolor={bg_color}@{bg_op:.2}:boxborderw=4"
				);
				let vf = if base.is_empty() { dt } else { format!("{base},{dt}") };
				(None, "-vf", vf)
			}
			WatermarkType::Image => {
				if let Some(img) = &wm.image_path {
					let margin = wm.margin.unwrap_or(10);
					let size_pct = wm.image_size.unwrap_or(15);
					let image_op = wm.image_opacity.unwrap_or(100);
					// Scale margin proportionally to the effective output size.
					let scale = if native_video_width > 0 {
						effective_video_width as f64 / native_video_width as f64
					} else {
						1.0
					};
					let scaled_margin = ((margin as f64 * scale).round() as u32).max(1);
					// Compute watermark width in pixels; -2 preserves the input
					// aspect ratio and rounds to an even number (safe for all codecs).
					let target_px = ((effective_video_width as f64 * size_pct as f64) / 100.0) as u32;
					let (x, y) = wm.position.overlay_coords(scaled_margin);

					// Append alpha filter only when opacity is not 100%.
					let wm_scale = if image_op < 100 {
						let op = image_op as f64 / 100.0;
						format!("[1:v]scale={target_px}:-2,format=rgba,colorchannelmixer=aa={op:.2}[wm_s]")
					} else {
						format!("[1:v]scale={target_px}:-2[wm_s]")
					};

					let fc = if base.is_empty() {
						format!(
							"{wm_scale};\
							 [0:v][wm_s]overlay={x}:{y}[out]"
						)
					} else {
						format!(
							"[0:v]{base}[vid];\
							 {wm_scale};\
							 [vid][wm_s]overlay={x}:{y}[out]"
						)
					};
					return (Some(img.clone()), "-filter_complex", fc);
				}
				// No image path resolved — fall back to base filters only.
				(None, "-vf", base)
			}
		},
		_ => (None, "-vf", base),
	}
}

/// Like `build_video_filters` but wraps the chain in the GIF palette split so
/// we get best-quality single-pass palette generation.
pub fn build_gif_filters(
	opts: &ProcessingOptions,
	fps: &str,
	gif_width: u32,
	native_video_width: u32,
) -> (Option<std::path::PathBuf>, String) {
	// The GIF-specific base: fps + lanczos scale to gif_width, preserving aspect ratio.
	// Use min(iw, gif_width) to avoid upscaling. -2 ensures even height (good practice).
	let gif_mid = format!("fps={fps},scale='min(iw,{gif_width})':-2:flags=lanczos");

	let (wm_path, flag, filter) = build_video_filters(opts, &gif_mid, gif_width, native_video_width);

	if flag == "-filter_complex" {
		// Replace the [out] terminal with the palette split.
		let fc = filter.replace(
			"[out]",
			"[wm];[wm]split[s0][s1];[s0]palettegen[p];[s1][p]paletteuse",
		);
		(wm_path, fc)
	} else {
		// Simple vf: append palette split.
		let vf = if filter.is_empty() {
			"split[s0][s1];[s0]palettegen[p];[s1][p]paletteuse".to_string()
		} else {
			format!("{filter},split[s0][s1];[s0]palettegen[p];[s1][p]paletteuse")
		};
		(None, vf)
	}
}

// ── FFprobe ───────────────────────────────────────────────────────────────────

/// Run FFprobe on a file and return (duration_secs, width, height).
pub async fn probe_video(path: &Path) -> Result<(f64, u32, u32)> {
	let output = Command::new("ffprobe")
		.args([
			"-v", "error",
			"-select_streams", "v:0",
			"-show_entries", "stream=width,height,duration",
			"-of", "csv=p=0",
		])
		.arg(path)
		.stdin(Stdio::null())
		.stdout(Stdio::piped())
		.stderr(Stdio::null())
		.output()
		.await?;

	if !output.status.success() {
		return Err(anyhow!("ffprobe failed"));
	}

	let stdout = String::from_utf8_lossy(&output.stdout);
	let parts: Vec<&str> = stdout.trim().split(',').collect();
	if parts.len() < 3 {
		return Err(anyhow!("unexpected ffprobe output: {stdout}"));
	}

	let width    = parts[0].parse::<u32>()?;
	let height   = parts[1].parse::<u32>()?;
	let duration = parts[2].parse::<f64>()?;

	Ok((duration, width, height))
}

// ── Thumbnail strip ───────────────────────────────────────────────────────────

/// Generate a horizontal tile sprite for the timeline.
/// Capped at MAX_STRIP_FRAMES frames regardless of video length.
pub async fn generate_thumbnail_strip(input: &Path, output: &Path, duration: f64) -> Result<()> {
	const MAX_STRIP_FRAMES: u32 = 120;

	let total_secs = duration.floor() as u32;
	let n_frames = total_secs.min(MAX_STRIP_FRAMES).max(1);
	let interval = (total_secs as f64 / n_frames as f64).max(1.0);
	let fps = format!("1/{}", interval.round() as u32);

	// Center-crop each frame to 160×80 so the sprite height is always constant.
	let vf = format!(
		"fps={fps},scale=160:80:force_original_aspect_ratio=increase,crop=160:80,tile={n_frames}x1"
	);

	let status = Command::new("ffmpeg")
		.args(["-y", "-i"])
		.arg(input)
		.args(["-vf", &vf, "-vframes", "1", "-q:v", "3"])
		.arg(output)
		.stdin(Stdio::null())
		.stdout(Stdio::null())
		.stderr(Stdio::null())
		.status()
		.await?;

	if !status.success() {
		return Err(anyhow!("ffmpeg thumbnail strip generation failed"));
	}

	Ok(())
}

// ── Frame extraction ──────────────────────────────────────────────────────────

/// Extract a single frame at `timestamp` seconds and write it as PNG to `output`.
pub async fn extract_frame(
	input: &Path,
	timestamp: f64,
	output: &Path,
	opts: &ProcessingOptions,
	effective_video_width: u32,
	native_video_width: u32,
) -> Result<()> {
	let (wm_path, flag, filter) = build_video_filters(opts, "", effective_video_width, native_video_width);

	let mut cmd = Command::new("ffmpeg");
	cmd.args(["-y", "-ss", &format!("{timestamp:.6}"), "-i"]);
	cmd.arg(input);

	if let Some(ref p) = wm_path {
		cmd.arg("-i").arg(p);
	}

	if !filter.is_empty() {
		cmd.args([flag, &filter]);
		if flag == "-filter_complex" {
			cmd.args(["-map", "[out]"]);
		}
	}

	cmd.args(["-vframes", "1", "-f", "image2", "-vcodec", "png"]);
	cmd.arg(output);

	let status = cmd
		.stdin(Stdio::null())
		.stdout(Stdio::null())
		.stderr(Stdio::null())
		.status()
		.await?;

	if !status.success() {
		return Err(anyhow!("ffmpeg frame extraction failed at t={timestamp}"));
	}

	Ok(())
}

/// Extract multiple frames and write them as PNG files into `output_dir`.
pub async fn extract_frames(
	input: &Path,
	timestamps: &[f64],
	output_dir: &Path,
	opts: &ProcessingOptions,
	effective_video_width: u32,
	native_video_width: u32,
) -> Result<Vec<(f64, std::path::PathBuf)>> {
	let mut results = Vec::with_capacity(timestamps.len());

	for &ts in timestamps {
		let filename = format!("frame_{ts:.3}.png");
		let out_path = output_dir.join(&filename);
		extract_frame(input, ts, &out_path, opts, effective_video_width, native_video_width).await?;
		results.push((ts, out_path));
	}

	Ok(results)
}

// ── Still image processing ────────────────────────────────────────────────────

/// Apply processing options (crop, scale, watermark) to a single still image.
/// Unlike `extract_frame`, this does not seek — it processes the entire input.
/// Used for the photo-edit mode where users upload photos directly.
pub async fn process_image(
	input: &Path,
	output: &Path,
	opts: &ProcessingOptions,
	image_width: u32,
) -> Result<()> {
	let (wm_path, flag, filter) = build_video_filters(opts, "", image_width, image_width);

	let mut cmd = Command::new("ffmpeg");
	cmd.args(["-y", "-i"]);
	cmd.arg(input);

	if let Some(ref p) = wm_path {
		cmd.arg("-i").arg(p);
	}

	if !filter.is_empty() {
		cmd.args([flag, &filter]);
		if flag == "-filter_complex" {
			cmd.args(["-map", "[out]"]);
		}
	}

	cmd.args(["-frames:v", "1", "-f", "image2", "-vcodec", "png"]);
	cmd.arg(output);

	let status = cmd
		.stdin(Stdio::null())
		.stdout(Stdio::null())
		.stderr(Stdio::null())
		.status()
		.await?;

	if !status.success() {
		return Err(anyhow!("ffmpeg image processing failed for {:?}", input));
	}

	Ok(())
}



/// Generate an animated GIF from a clip segment.
/// Uses a single-pass embedded palette for best quality.
pub async fn generate_gif(
	input: &Path,
	start: f64,
	duration: f64,
	width: u32,
	fps: u32,
	output: &Path,
	opts: &ProcessingOptions,
	native_video_width: u32,
) -> Result<()> {
	let fps_str = fps.to_string();
	let (wm_path, filter_str) = build_gif_filters(opts, &fps_str, width, native_video_width);

	let has_wm_image = wm_path.is_some();

	let mut cmd = Command::new("ffmpeg");
	cmd.args([
		"-y",
		"-ss", &format!("{start:.6}"),
		"-t",  &format!("{duration:.6}"),
		"-i",
	]);
	cmd.arg(input);

	if let Some(ref p) = wm_path {
		cmd.arg("-i").arg(p);
	}

	let flag = if has_wm_image { "-filter_complex" } else { "-vf" };
	cmd.args([flag, &filter_str]);

	cmd.arg(output);

	let status = cmd
		.stdin(Stdio::null())
		.stdout(Stdio::null())
		.stderr(Stdio::null())
		.status()
		.await?;

	if !status.success() {
		return Err(anyhow!("ffmpeg gif generation failed"));
	}

	Ok(())
}

#[cfg(test)]
mod tests {
	use super::*;

	#[tokio::test]
	async fn probe_nonexistent_file_returns_error() {
		let result = probe_video(Path::new("/tmp/does_not_exist.mp4")).await;
		assert!(result.is_err());
	}

	#[test]
	fn build_video_filters_empty_opts() {
		let opts = ProcessingOptions::default();
		let (wm, flag, filter) = build_video_filters(&opts, "", 1920, 1920);
		assert!(wm.is_none());
		assert_eq!(flag, "-vf");
		assert!(filter.is_empty());
	}

	#[test]
	fn build_video_filters_max_width() {
		let opts = ProcessingOptions { max_width: Some(1280), ..Default::default() };
		let (_, _, filter) = build_video_filters(&opts, "", 1920, 1920);
		assert!(filter.contains("scale="));
		assert!(filter.contains("1280"));
	}

	#[test]
	fn build_gif_filters_no_watermark() {
		let opts = ProcessingOptions::default();
		let (wm, filter) = build_gif_filters(&opts, "1/2", 640, 1920);
		assert!(wm.is_none());
		assert!(filter.contains("fps=1/2"));
		assert!(filter.contains("scale="));
		assert!(filter.contains("640"));
		assert!(filter.contains("palettegen"));
		assert!(filter.contains("paletteuse"));
		// Must NOT force a fixed 80px height
		assert!(!filter.contains(":80"));
	}

	#[test]
	fn build_video_filters_with_crop() {
		use crate::models::processing::CropRect;
		let opts = ProcessingOptions {
			crop: Some(CropRect { x: 0.1, y: 0.2, width: 0.7, height: 0.6 }),
			..Default::default()
		};
		let (_, _, filter) = build_video_filters(&opts, "", 1920, 1920);
		assert!(filter.contains("crop="));
		assert!(filter.contains("iw*0.7"));
		assert!(filter.contains("ih*0.6"));
	}

	#[test]
	fn build_video_filters_crop_full_frame_is_skipped() {
		use crate::models::processing::CropRect;
		let opts = ProcessingOptions {
			crop: Some(CropRect { x: 0.0, y: 0.0, width: 1.0, height: 1.0 }),
			..Default::default()
		};
		let (_, _, filter) = build_video_filters(&opts, "", 1920, 1920);
		// Full-frame crop is not meaningful, so no crop filter
		assert!(!filter.contains("crop="));
	}

	#[test]
	fn build_video_filters_text_watermark() {
		use crate::models::processing::{WatermarkOptions, WatermarkPosition, WatermarkType};
		let opts = ProcessingOptions {
			watermark: Some(WatermarkOptions {
				enabled: true,
				wm_type: WatermarkType::Text,
				text: Some("© Framesnap".to_string()),
				color: Some("yellow".to_string()),
				font_size: Some(32),
				margin: None,
				image_size: None,
				background_color: None,
				text_opacity: None,
				background_opacity: None,
				image_opacity: None,
				position: WatermarkPosition::BottomRight,
				image_path: None,
			}),
			..Default::default()
		};
		let (extra, flag, filter) = build_video_filters(&opts, "", 1920, 1920);
		assert!(extra.is_none());
		assert_eq!(flag, "-vf");
		assert!(filter.contains("drawtext="));
		assert!(filter.contains("© Framesnap"));
		assert!(filter.contains("fontcolor=yellow"));
		// native == effective, so fontsize is unchanged
		assert!(filter.contains("fontsize=32"));
	}

	#[test]
	fn build_video_filters_text_watermark_custom_margin() {
		use crate::models::processing::{WatermarkOptions, WatermarkPosition, WatermarkType};
		let opts = ProcessingOptions {
			watermark: Some(WatermarkOptions {
				enabled: true,
				wm_type: WatermarkType::Text,
				text: Some("test".to_string()),
				color: None,
				font_size: None,
				margin: Some(40),
				image_size: None,
				background_color: None,
				text_opacity: None,
				background_opacity: None,
				image_opacity: None,
				position: WatermarkPosition::BottomRight,
				image_path: None,
			}),
			..Default::default()
		};
		let (_, _, filter) = build_video_filters(&opts, "", 1920, 1920);
		// native == effective, so margin is unchanged at 40
		assert!(filter.contains("x=w-tw-40"));
		assert!(filter.contains("y=h-th-40"));
	}

	#[test]
	fn build_video_filters_text_watermark_scales_for_smaller_output() {
		use crate::models::processing::{WatermarkOptions, WatermarkPosition, WatermarkType};
		// Simulate a GIF at 640px from a 1920px native video.
		// fontsize=100 should be scaled to round(100 * 640/1920) = 33.
		// margin=30 should be scaled to round(30 * 640/1920) = 10.
		let opts = ProcessingOptions {
			watermark: Some(WatermarkOptions {
				enabled: true,
				wm_type: WatermarkType::Text,
				text: Some("test".to_string()),
				color: None,
				font_size: Some(100),
				margin: Some(30),
				image_size: None,
				background_color: None,
				text_opacity: None,
				background_opacity: None,
				image_opacity: None,
				position: WatermarkPosition::BottomRight,
				image_path: None,
			}),
			..Default::default()
		};
		let (_, _, filter) = build_video_filters(&opts, "", 640, 1920);
		assert!(filter.contains("fontsize=33"), "fontsize should scale 100 * 640/1920 ≈ 33");
		assert!(filter.contains("x=w-tw-10"), "margin should scale 30 * 640/1920 ≈ 10");
	}

	#[test]
	fn build_gif_filters_text_watermark_scales_font() {
		use crate::models::processing::{WatermarkOptions, WatermarkPosition, WatermarkType};
		// GIF medium (640px) from 1920px native: fontsize=96 → 96 * 640/1920 = 32
		let opts = ProcessingOptions {
			watermark: Some(WatermarkOptions {
				enabled: true,
				wm_type: WatermarkType::Text,
				text: Some("hello".to_string()),
				color: None,
				font_size: Some(96),
				margin: None,
				image_size: None,
				background_color: None,
				text_opacity: None,
				background_opacity: None,
				image_opacity: None,
				position: WatermarkPosition::BottomRight,
				image_path: None,
			}),
			..Default::default()
		};
		let (_, filter) = build_gif_filters(&opts, "15", 640, 1920);
		assert!(filter.contains("fontsize=32"), "fontsize should scale 96 * 640/1920 = 32 for a 640px GIF");
	}

	#[test]
	fn build_video_filters_disabled_watermark_is_skipped() {
		use crate::models::processing::{WatermarkOptions, WatermarkPosition, WatermarkType};
		let opts = ProcessingOptions {
			watermark: Some(WatermarkOptions {
				enabled: false,
				wm_type: WatermarkType::Text,
				text: Some("should not appear".to_string()),
				color: None,
				font_size: None,
				margin: None,
				image_size: None,
				background_color: None,
				text_opacity: None,
				background_opacity: None,
				image_opacity: None,
				position: WatermarkPosition::BottomRight,
				image_path: None,
			}),
			..Default::default()
		};
		let (_, _, filter) = build_video_filters(&opts, "", 1920, 1920);
		assert!(!filter.contains("drawtext="));
	}

	#[test]
	fn build_video_filters_image_watermark() {
		use crate::models::processing::{WatermarkOptions, WatermarkPosition, WatermarkType};
		use std::path::PathBuf;
		let opts = ProcessingOptions {
			watermark: Some(WatermarkOptions {
				enabled: true,
				wm_type: WatermarkType::Image,
				text: None,
				color: None,
				font_size: None,
				margin: None,
				image_size: None, // defaults to 15%
				background_color: None,
				text_opacity: None,
				background_opacity: None,
				image_opacity: None,
				position: WatermarkPosition::BottomRight,
				image_path: Some(PathBuf::from("/tmp/wm.png")),
			}),
			..Default::default()
		};
		let (extra, flag, filter) = build_video_filters(&opts, "", 1920, 1920);
		assert!(extra.is_some());
		assert_eq!(flag, "-filter_complex");
		// 15% of 1920 = 288px; -2 preserves aspect ratio
		assert!(filter.contains("scale=288:-2"), "should use explicit scale for proportional sizing");
		assert!(filter.contains("overlay="));
		// Must NOT use scale2ref (which broke aspect ratio)
		assert!(!filter.contains("scale2ref"), "must not use scale2ref");
	}

	#[test]
	fn build_video_filters_image_watermark_custom_size() {
		use crate::models::processing::{WatermarkOptions, WatermarkPosition, WatermarkType};
		use std::path::PathBuf;
		let opts = ProcessingOptions {
			watermark: Some(WatermarkOptions {
				enabled: true,
				wm_type: WatermarkType::Image,
				text: None,
				color: None,
				font_size: None,
				margin: None,
				image_size: Some(25),
				background_color: None,
				text_opacity: None,
				background_opacity: None,
				image_opacity: None,
				position: WatermarkPosition::TopLeft,
				image_path: Some(PathBuf::from("/tmp/wm.png")),
			}),
			..Default::default()
		};
		let (_, _, filter) = build_video_filters(&opts, "", 1920, 1920);
		// 25% of 1920 = 480px
		assert!(filter.contains("scale=480:-2"), "25% of 1920px should produce scale=480:-2");
	}

	#[test]
	fn build_video_filters_image_watermark_no_path_falls_back() {
		use crate::models::processing::{WatermarkOptions, WatermarkPosition, WatermarkType};
		let opts = ProcessingOptions {
			watermark: Some(WatermarkOptions {
				enabled: true,
				wm_type: WatermarkType::Image,
				text: None,
				color: None,
				font_size: None,
				margin: None,
				image_size: None,
				background_color: None,
				text_opacity: None,
				background_opacity: None,
				image_opacity: None,
				position: WatermarkPosition::TopLeft,
				image_path: None, // no path resolved
			}),
			..Default::default()
		};
		let (extra, flag, _filter) = build_video_filters(&opts, "", 1920, 1920);
		assert!(extra.is_none());
		assert_eq!(flag, "-vf");
	}

	#[test]
	fn build_gif_filters_with_max_width() {
		let opts = ProcessingOptions {
			max_width: Some(480),
			..Default::default()
		};
		let (_, filter) = build_gif_filters(&opts, "10", 320, 1920);
		assert!(filter.contains("fps=10"));
		assert!(filter.contains("scale="));
		assert!(filter.contains("320"));
		assert!(filter.contains("palettegen"));
		// aspect ratio must be preserved (no fixed height)
		assert!(!filter.contains(":80"));
	}
}
