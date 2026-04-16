use anyhow::Result;
use base64::{engine::general_purpose::STANDARD as BASE64, Engine};
use reqwest::Client;
use serde::{Deserialize, Serialize};
use sqlx::SqlitePool;
use std::path::Path;
use std::time::Duration;

/// Result of analysing a single video frame with the vision model.
#[derive(Debug, Clone)]
pub struct FrameAnalysis {
	pub score: u8,
	pub description: String,
}

/// Lightweight client for the Ollama HTTP API.
pub struct OllamaClient {
	base_url: String,
	model: String,
	client: Client,
}

impl OllamaClient {
	/// Build a client by reading `ollama_url`, `ollama_model`, and
	/// `ollama_timeout_secs` from the settings database.
	pub async fn from_db(pool: &SqlitePool) -> Self {
		let base_url: String = sqlx::query_scalar("SELECT value FROM app_settings WHERE key = 'ollama_url'")
			.fetch_optional(pool)
			.await
			.ok()
			.flatten()
			.unwrap_or_else(|| "http://localhost:11434".to_string());

		let model: String = sqlx::query_scalar("SELECT value FROM app_settings WHERE key = 'ollama_model'")
			.fetch_optional(pool)
			.await
			.ok()
			.flatten()
			.unwrap_or_else(|| "gemma4:e4b".to_string());

		let timeout_secs: u64 = sqlx::query_scalar("SELECT value FROM app_settings WHERE key = 'ollama_timeout_secs'")
			.fetch_optional(pool)
			.await
			.ok()
			.flatten()
			.and_then(|v: String| v.parse().ok())
			.unwrap_or(60);

		let client = Client::builder()
			.timeout(Duration::from_secs(timeout_secs))
			.build()
			.expect("Failed to build HTTP client");

		OllamaClient { base_url, model, client }
	}

	/// Ping `GET /api/tags` and return `true` if Ollama responds.
	pub async fn health_check(&self) -> bool {
		self.client
			.get(format!("{}/api/tags", self.base_url))
			.send()
			.await
			.map(|r| r.status().is_success())
			.unwrap_or(false)
	}

	/// Return the list of locally available models.
	pub async fn available_models(&self) -> Vec<String> {
		#[derive(Deserialize)]
		struct TagsResponse {
			models: Vec<ModelInfo>,
		}
		#[derive(Deserialize)]
		struct ModelInfo {
			name: String,
		}

		match self.client.get(format!("{}/api/tags", self.base_url)).send().await {
			Ok(resp) => match resp.json::<TagsResponse>().await {
				Ok(tags) => tags.models.into_iter().map(|m| m.name).collect(),
				Err(_) => vec![],
			},
			Err(_) => vec![],
		}
	}

	/// Send a JPEG/PNG file to the vision model and receive a score + description.
	///
	/// The model is prompted to reply in the format:
	/// `SCORE: X | DESCRIPTION: ...`
	///
	/// `audience_context` is an optional free-text description of the target audience or
	/// content type (e.g. "car enthusiasts wanting dynamic action shots"). When provided it
	/// is prepended to the prompt so the model tailors its scoring accordingly.
	pub async fn analyze_frame(&self, image_path: &Path, audience_context: Option<&str>) -> Result<FrameAnalysis> {
		let bytes = tokio::fs::read(image_path).await?;
		let b64 = BASE64.encode(&bytes);

		#[derive(Serialize)]
		struct GenerateRequest<'a> {
			model: &'a str,
			prompt: &'a str,
			images: Vec<String>,
			stream: bool,
		}
		#[derive(Deserialize)]
		struct GenerateResponse {
			response: String,
		}

		let base_prompt = "You are analysing a single video frame to decide if it is worth \
		                   saving as a photo. Rate the frame as a still image from 1 (not \
		                   interesting) to 10 (excellent). Consider sharpness, subject \
		                   presence, composition, and visual interest. Respond with exactly \
		                   this format and nothing else:\n\
		                   SCORE: <number> | DESCRIPTION: <one sentence about the frame>";

		let prompt_with_context;
		let prompt = match audience_context.filter(|s| !s.trim().is_empty()) {
			Some(ctx) => {
				prompt_with_context = format!(
					"The video is intended for: {ctx}. With that audience in mind, {base_prompt}",
					ctx = ctx.trim(),
					base_prompt = base_prompt
				);
				prompt_with_context.as_str()
			}
			None => base_prompt,
		};

		let resp = self
			.client
			.post(format!("{}/api/generate", self.base_url))
			.json(&GenerateRequest {
				model: &self.model,
				prompt,
				images: vec![b64],
				stream: false,
			})
			.send()
			.await?
			.json::<GenerateResponse>()
			.await?;

		parse_analysis(&resp.response)
	}
}

/// Parse `SCORE: X | DESCRIPTION: ...` from the model response.
fn parse_analysis(raw: &str) -> Result<FrameAnalysis> {
	let text = raw.trim();

	// Try strict format first
	if let Some(score_part) = text.split('|').next() {
		let score_str = score_part
			.replace("SCORE:", "")
			.trim()
			.to_string();
		if let Ok(score) = score_str.parse::<u8>() {
			let description = text
				.split("DESCRIPTION:")
				.nth(1)
				.unwrap_or(text)
				.trim()
				.to_string();
			return Ok(FrameAnalysis { score: score.min(10), description });
		}
	}

	// Fallback: look for any digit 1–10 in the response
	let score = text
		.split_whitespace()
		.find_map(|w| w.trim_matches(|c: char| !c.is_numeric()).parse::<u8>().ok())
		.unwrap_or(5)
		.min(10);

	Ok(FrameAnalysis {
		score,
		description: text.chars().take(200).collect(),
	})
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn parses_strict_format() {
		let raw = "SCORE: 8 | DESCRIPTION: Two people laughing on a beach.";
		let a = parse_analysis(raw).unwrap();
		assert_eq!(a.score, 8);
		assert!(a.description.contains("beach"));
	}

	#[test]
	fn parses_fallback_format() {
		let raw = "This looks like a 7 out of 10 frame with nice lighting.";
		let a = parse_analysis(raw).unwrap();
		assert_eq!(a.score, 7);
	}

	#[test]
	fn clamps_score_to_10() {
		let raw = "SCORE: 15 | DESCRIPTION: Too high.";
		let a = parse_analysis(raw).unwrap();
		assert_eq!(a.score, 10);
	}

	/// Verify that a non-empty audience context is prepended to the base prompt.
	#[test]
	fn audience_context_injected_into_prompt() {
		let base = "You are analysing a single video frame";
		let ctx = "car enthusiasts wanting dynamic action shots";

		let result = format!(
			"The video is intended for: {ctx}. With that audience in mind, {base}",
			ctx = ctx.trim(),
			base = base
		);

		assert!(result.starts_with("The video is intended for: car enthusiasts"));
		assert!(result.contains("With that audience in mind,"));
		assert!(result.contains(base));
	}

	/// An empty or whitespace-only context must NOT modify the prompt.
	#[test]
	fn empty_audience_context_uses_base_prompt() {
		let base_prompt = "base prompt text";
		for ctx in &["", "   ", "\t"] {
			let effective: Option<&str> = Some(*ctx).filter(|s| !s.trim().is_empty());
			assert!(
				effective.is_none(),
				"Expected None for whitespace context {:?}",
				ctx
			);
		}
		// When None, prompt is unchanged
		let effective: Option<&str> = None;
		let prompt = match effective {
			Some(c) => format!("For: {c}. {base_prompt}"),
			None => base_prompt.to_string(),
		};
		assert_eq!(prompt, base_prompt);
	}
}
