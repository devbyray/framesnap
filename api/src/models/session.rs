use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use serde::{Deserialize, Serialize};

/// Metadata about a directly uploaded photo (not extracted from video).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UploadedPhoto {
	pub id: String,
	pub file_path: PathBuf,
	pub width: u32,
	pub height: u32,
}

/// Metadata about an uploaded video session.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VideoSession {
	pub session_id: String,
	pub file_path: PathBuf,
	pub duration: f64,
	pub width: u32,
	pub height: u32,
	pub created_at: u64,
	/// Photos uploaded directly for the photo-edit mode.
	#[serde(default)]
	pub uploaded_photos: Vec<UploadedPhoto>,
	/// True when the session was created for photo editing (no video file).
	#[serde(default)]
	pub is_photo_only: bool,
}

/// Thread-safe in-memory session store.
pub type SessionStore = Arc<Mutex<HashMap<String, VideoSession>>>;

pub fn new_session_store() -> SessionStore {
	Arc::new(Mutex::new(HashMap::new()))
}
