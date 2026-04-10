use actix_files::NamedFile;
use actix_web::{web, HttpRequest, Result};

use crate::models::session::SessionStore;

pub async fn stream(
	req: HttpRequest,
	path: web::Path<String>,
	sessions: web::Data<SessionStore>,
) -> Result<NamedFile> {
	let session_id = path.into_inner();
	let file_path = {
		let store = sessions.lock().unwrap();
		match store.get(&session_id) {
			Some(s) => s.file_path.clone(),
			None => return Err(actix_web::error::ErrorNotFound("Session not found")),
		}
	};

	Ok(NamedFile::open(file_path)?.use_last_modified(true))
}
