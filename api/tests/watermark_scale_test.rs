/// Integration tests for watermark PNG aspect-ratio correctness.
///
/// These tests require FFmpeg and FFprobe to be installed on the host.
/// Run them explicitly with:
///   cargo test -- --ignored
///
/// Each test creates synthetic input files via FFmpeg lavfi (no real video needed),
/// runs frame extraction, and verifies the output with the `image` crate.
use std::path::PathBuf;

use video_to_photo_api::models::processing::{
	ProcessingOptions, WatermarkOptions, WatermarkPosition, WatermarkType,
};
use video_to_photo_api::services::ffmpeg::extract_frame;

/// Create a solid-blue 1920×1080 single-frame PNG using ffmpeg lavfi.
async fn create_blue_frame(path: &PathBuf) {
	let status = tokio::process::Command::new("ffmpeg")
		.args([
			"-y",
			"-f", "lavfi",
			"-i", "color=c=blue:size=1920x1080:rate=1",
			"-frames:v", "1",
			"-vcodec", "png",
		])
		.arg(path)
		.stdout(std::process::Stdio::null())
		.stderr(std::process::Stdio::null())
		.status()
		.await
		.expect("ffmpeg must be installed");
	assert!(status.success(), "ffmpeg failed to create test frame");
}

/// Create a solid-red 512×128 PNG watermark (4:1 aspect ratio).
async fn create_red_watermark(path: &PathBuf) {
	let status = tokio::process::Command::new("ffmpeg")
		.args([
			"-y",
			"-f", "lavfi",
			"-i", "color=c=red:size=512x128:rate=1",
			"-frames:v", "1",
			"-vcodec", "png",
		])
		.arg(path)
		.stdout(std::process::Stdio::null())
		.stderr(std::process::Stdio::null())
		.status()
		.await
		.expect("ffmpeg must be installed");
	assert!(status.success(), "ffmpeg failed to create watermark PNG");
}

/// Return the bounding box of pixels that match the predicate in an RGB8 image.
/// Returns `(min_x, min_y, max_x, max_y)` or `None` if no pixel matches.
fn find_pixel_bounds(
	img: &image::RgbImage,
	pred: impl Fn([u8; 3]) -> bool,
) -> Option<(u32, u32, u32, u32)> {
	let (w, h) = img.dimensions();
	let mut min_x = w;
	let mut min_y = h;
	let mut max_x = 0u32;
	let mut max_y = 0u32;
	let mut found = false;

	for y in 0..h {
		for x in 0..w {
			let p = img.get_pixel(x, y).0;
			if pred(p) {
				min_x = min_x.min(x);
				min_y = min_y.min(y);
				max_x = max_x.max(x);
				max_y = max_y.max(y);
				found = true;
			}
		}
	}

	if found { Some((min_x, min_y, max_x, max_y)) } else { None }
}

/// A pixel is "red" when R > 200 and G < 50 and B < 50.
fn is_red(p: [u8; 3]) -> bool {
	p[0] > 200 && p[1] < 50 && p[2] < 50
}

#[tokio::test]
#[ignore]
async fn watermark_image_preserves_4_to_1_aspect_ratio_at_25_percent() {
	let test_dir = PathBuf::from("/tmp/wm_scale_test_25");
	tokio::fs::create_dir_all(&test_dir).await.unwrap();

	let video_path = test_dir.join("blue_1920x1080.png");
	let watermark_path = test_dir.join("red_512x128.png");
	let output_path = test_dir.join("output.png");

	create_blue_frame(&video_path).await;
	create_red_watermark(&watermark_path).await;

	// watermark at 25% of 1920 → expected: 480px wide, 120px tall (4:1 ratio preserved)
	let opts = ProcessingOptions {
		watermark: Some(WatermarkOptions {
			enabled: true,
			wm_type: WatermarkType::Image,
			text: None,
			color: None,
			font_size: None,
			margin: Some(0),
			image_size: Some(25),
			background_color: None,
			text_opacity: None,
			background_opacity: None,
			image_opacity: None,
			position: WatermarkPosition::TopLeft,
			image_path: Some(watermark_path),
		}),
		..Default::default()
	};

	extract_frame(&video_path, 0.0, &output_path, &opts, 1920, 1920)
		.await
		.expect("frame extraction must succeed");

	let img = image::open(&output_path)
		.expect("output PNG must be readable")
		.into_rgb8();

	let bounds = find_pixel_bounds(&img, is_red)
		.expect("red watermark pixels must exist in the output");

	let (min_x, min_y, max_x, max_y) = bounds;
	let actual_width = max_x - min_x + 1;
	let actual_height = max_y - min_y + 1;

	// Allow ±2px tolerance for FFmpeg rounding
	let tolerance = 2u32;
	let expected_w = 480u32;
	let expected_h = 120u32; // 128 × (480/512) = 120

	assert!(
		actual_width.abs_diff(expected_w) <= tolerance,
		"watermark width should be ~{expected_w}px, got {actual_width}px"
	);
	assert!(
		actual_height.abs_diff(expected_h) <= tolerance,
		"watermark height should be ~{expected_h}px (4:1 ratio preserved), got {actual_height}px"
	);

	let _ = tokio::fs::remove_dir_all(&test_dir).await;
}

#[tokio::test]
#[ignore]
async fn watermark_image_preserves_aspect_ratio_at_15_percent_default() {
	let test_dir = PathBuf::from("/tmp/wm_scale_test_15");
	tokio::fs::create_dir_all(&test_dir).await.unwrap();

	let video_path = test_dir.join("blue_1920x1080.png");
	let watermark_path = test_dir.join("red_512x128.png");
	let output_path = test_dir.join("output.png");

	create_blue_frame(&video_path).await;
	create_red_watermark(&watermark_path).await;

	// watermark at 15% (default) of 1920 → expected: 288px wide, 72px tall (4:1 ratio)
	let opts = ProcessingOptions {
		watermark: Some(WatermarkOptions {
			enabled: true,
			wm_type: WatermarkType::Image,
			text: None,
			color: None,
			font_size: None,
			margin: Some(0),
			image_size: None, // use default (15%)
			background_color: None,
			text_opacity: None,
			background_opacity: None,
			image_opacity: None,
			position: WatermarkPosition::TopLeft,
			image_path: Some(watermark_path),
		}),
		..Default::default()
	};

	extract_frame(&video_path, 0.0, &output_path, &opts, 1920, 1920)
		.await
		.expect("frame extraction must succeed");

	let img = image::open(&output_path)
		.expect("output PNG must be readable")
		.into_rgb8();

	let bounds = find_pixel_bounds(&img, is_red)
		.expect("red watermark pixels must exist in the output");

	let (min_x, min_y, max_x, max_y) = bounds;
	let actual_width = max_x - min_x + 1;
	let actual_height = max_y - min_y + 1;

	let tolerance = 2u32;
	let expected_w = 288u32; // 15% of 1920
	let expected_h = 72u32;  // 128 × (288/512) = 72

	assert!(
		actual_width.abs_diff(expected_w) <= tolerance,
		"watermark width should be ~{expected_w}px, got {actual_width}px"
	);
	assert!(
		actual_height.abs_diff(expected_h) <= tolerance,
		"watermark height should be ~{expected_h}px (4:1 ratio), got {actual_height}px"
	);

	let _ = tokio::fs::remove_dir_all(&test_dir).await;
}
