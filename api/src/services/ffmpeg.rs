use std::path::Path;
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
		.output()
		.await?;

	if !output.status.success() {
		return Err(anyhow!("ffprobe failed: {}", String::from_utf8_lossy(&output.stderr)));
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

/// Generate a WebP thumbnail strip: one frame per second, scaled to 160px wide.
/// Returns the path to the generated image file.
pub async fn generate_thumbnail_strip(input: &Path, output: &Path, duration: f64) -> Result<()> {
	let fps = "1";
	let scale = "160:-1";

	let status = Command::new("ffmpeg")
		.args(["-y", "-i"])
		.arg(input)
		.args([
			"-vf",
			&format!("fps={fps},scale={scale}"),
			"-frames:v",
			&duration.ceil().to_string(),
		])
		.arg(output)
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
		.status()
		.await?;

	if !status.success() {
		return Err(anyhow!("ffmpeg frame extraction failed at t={timestamp}"));
	}

	Ok(())
}

/// Extract multiple frames and write them as PNG files into `output_dir`.
/// Returns a list of (timestamp, file_path) tuples.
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

#[cfg(test)]
mod tests {
	use super::*;

	/// probe_video returns an error for a non-existent file.
	#[tokio::test]
	async fn probe_nonexistent_file_returns_error() {
		let result = probe_video(Path::new("/tmp/does_not_exist.mp4")).await;
		assert!(result.is_err());
	}
}
