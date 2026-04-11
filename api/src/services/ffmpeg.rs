use std::path::Path;
use std::process::Stdio;
use anyhow::{anyhow, Result};
use tokio::process::Command;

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

	let width = parts[0].parse::<u32>()?;
	let height = parts[1].parse::<u32>()?;
	let duration = parts[2].parse::<f64>()?;

	Ok((duration, width, height))
}

/// Generate a horizontal tile sprite for the timeline.
/// Capped at MAX_STRIP_FRAMES frames regardless of video length, so a 2-hour
/// video doesn't produce a 7200-frame FFmpeg job.
pub async fn generate_thumbnail_strip(input: &Path, output: &Path, duration: f64) -> Result<()> {
	const MAX_STRIP_FRAMES: u32 = 120;

	let total_secs = duration.floor() as u32;
	let n_frames = total_secs.min(MAX_STRIP_FRAMES).max(1);
	// Choose an interval so we always get at most MAX_STRIP_FRAMES frames.
	let interval = (total_secs as f64 / n_frames as f64).max(1.0);
	let fps = format!("1/{}", interval.round() as u32);

	// Center-crop each frame to 160×80 so the sprite height always matches the
	// timeline container exactly — no vertical distortion regardless of video
	// aspect ratio. force_original_aspect_ratio=increase scales up to at least
	// 160×80, then crop takes the center slice.
	let vf = format!("fps={fps},scale=160:80:force_original_aspect_ratio=increase,crop=160:80,tile={n_frames}x1");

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

/// Extract a single frame at `timestamp` seconds and write it as PNG to `output`.
pub async fn extract_frame(input: &Path, timestamp: f64, output: &Path) -> Result<()> {
	let status = Command::new("ffmpeg")
		.args(["-y", "-ss", &format!("{timestamp:.6}"), "-i"])
		.arg(input)
		.args(["-vframes", "1", "-f", "image2", "-vcodec", "png"])
		.arg(output)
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
) -> Result<Vec<(f64, std::path::PathBuf)>> {
	let mut results = Vec::with_capacity(timestamps.len());

	for &ts in timestamps {
		let filename = format!("frame_{ts:.3}.png");
		let out_path = output_dir.join(&filename);
		extract_frame(input, ts, &out_path).await?;
		results.push((ts, out_path));
	}

	Ok(results)
}

/// Generate an animated GIF from a clip segment using a single-pass embedded
/// palette for the best possible color quality without temp files.
///
/// * `start` — clip start in seconds
/// * `duration` — clip length in seconds (caller must enforce ≤ 10 s)
/// * `width` — output width in pixels; height is proportional to source
/// * `fps` — output frame rate
pub async fn generate_gif(
	input: &Path,
	start: f64,
	duration: f64,
	width: u32,
	fps: u32,
	output: &Path,
) -> Result<()> {
	// Single-pass with split palette: generates palette from actual frames and
	// uses it — far better quality than the default 256-color quantisation.
	let vf = format!(
		"fps={fps},scale={width}:-1:flags=lanczos,split[s0][s1];[s0]palettegen[p];[s1][p]paletteuse"
	);

	let status = Command::new("ffmpeg")
		.args([
			"-y",
			"-ss", &format!("{start:.6}"),
			"-t",  &format!("{duration:.6}"),
			"-i",
		])
		.arg(input)
		.args(["-vf", &vf])
		.arg(output)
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
}

