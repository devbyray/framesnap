use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use serde::{Deserialize, Serialize};

/// Metadata about an uploaded video session.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VideoSession {
	pub session_id: String,
	pub file_path: PathBuf,
	pub duration: f64,
	pub width: u32,
	pub height: u32,
	pub created_at: u64,
}

/// Thread-safe in-memory session store.
pub type SessionStore = Arc<Mutex<HashMap<String, VideoSession>>>;

pub fn new_session_store() -> SessionStore {
	Arc::new(Mutex::new(HashMap::new()))
}
