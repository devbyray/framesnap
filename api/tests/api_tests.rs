/// Integration tests for the video-to-photo API handlers.
/// These use actix-web's test utilities to exercise each route.
use actix_web::{test, web, App};
use serial_test::serial;
use video_to_photo_api::handlers;
use video_to_photo_api::models::session::new_session_store;

#[actix_web::test]
async fn upload_without_file_returns_bad_request() {
	let sessions = new_session_store();
	let app = test::init_service(
		App::new()
			.app_data(web::Data::new(sessions.clone()))
			.route("/api/upload", web::post().to(handlers::upload::upload)),
	)
	.await;

	let req = test::TestRequest::post()
		.uri("/api/upload")
		.insert_header(("content-type", "multipart/form-data; boundary=----boundary"))
		.set_payload("------boundary--")
		.to_request();

	let resp = test::call_service(&app, req).await;
	assert!(
		resp.status().is_client_error(),
		"Expected 4xx, got {}",
		resp.status()
	);
}

#[actix_web::test]
async fn thumbnails_unknown_session_returns_not_found() {
	let sessions = new_session_store();
	let app = test::init_service(
		App::new()
			.app_data(web::Data::new(sessions.clone()))
			.route(
				"/api/thumbnails/{session_id}",
				web::get().to(handlers::thumbnails::thumbnails),
			),
	)
	.await;

	let req = test::TestRequest::get()
		.uri("/api/thumbnails/nonexistent-session")
		.to_request();

	let resp = test::call_service(&app, req).await;
	assert_eq!(resp.status(), 404);
}

#[actix_web::test]
async fn frame_unknown_session_returns_not_found() {
	let sessions = new_session_store();
	let app = test::init_service(
		App::new()
			.app_data(web::Data::new(sessions.clone()))
			.route(
				"/api/frame/{session_id}",
				web::get().to(handlers::frame::frame),
			),
	)
	.await;

	let req = test::TestRequest::get()
		.uri("/api/frame/nonexistent-session?t=5.0")
		.to_request();

	let resp = test::call_service(&app, req).await;
	assert_eq!(resp.status(), 404);
}

#[actix_web::test]
async fn export_unknown_session_returns_not_found() {
	let sessions = new_session_store();
	let app = test::init_service(
		App::new()
			.app_data(web::Data::new(sessions.clone()))
			.route(
				"/api/export/{session_id}",
				web::post().to(handlers::export::export),
			),
	)
	.await;

	let req = test::TestRequest::post()
		.uri("/api/export/nonexistent-session")
		.set_json(serde_json::json!({ "timestamps": [1.0, 2.0] }))
		.to_request();

	let resp = test::call_service(&app, req).await;
	assert_eq!(resp.status(), 404);
}

#[actix_web::test]
async fn export_empty_timestamps_returns_bad_request() {
	let sessions = new_session_store();
	let app = test::init_service(
		App::new()
			.app_data(web::Data::new(sessions.clone()))
			.route(
				"/api/export/{session_id}",
				web::post().to(handlers::export::export),
			),
	)
	.await;

	let req = test::TestRequest::post()
		.uri("/api/export/any-session")
		.set_json(serde_json::json!({ "timestamps": [] }))
		.to_request();

	let resp = test::call_service(&app, req).await;
	assert_eq!(resp.status(), 400);
}

#[actix_web::test]
async fn delete_unknown_session_returns_not_found() {
	let sessions = new_session_store();
	let app = test::init_service(
		App::new()
			.app_data(web::Data::new(sessions.clone()))
			.route(
				"/api/session/{session_id}",
				web::delete().to(handlers::cleanup::delete_session),
			),
	)
	.await;

	let req = test::TestRequest::delete()
		.uri("/api/session/nonexistent-session")
		.to_request();

	let resp = test::call_service(&app, req).await;
	assert_eq!(resp.status(), 404);
}

// ── Settings handler tests ────────────────────────────────────────────────────

async fn make_test_pool() -> sqlx::SqlitePool {
	let pool = sqlx::SqlitePool::connect("sqlite::memory:")
		.await
		.expect("in-memory db");
	sqlx::query(
		"CREATE TABLE IF NOT EXISTS app_settings (key TEXT PRIMARY KEY, value TEXT NOT NULL)"
	)
	.execute(&pool)
	.await
	.unwrap();
	sqlx::query(
		"INSERT OR IGNORE INTO app_settings (key, value) VALUES ('ollama_url','http://localhost:11434'),('ollama_model','gemma4:e4b'),('ollama_timeout_secs','60')"
	)
	.execute(&pool)
	.await
	.unwrap();
	sqlx::query(
		"CREATE TABLE IF NOT EXISTS watermark_defaults (id INTEGER PRIMARY KEY CHECK (id=1), wm_type TEXT, text TEXT, color TEXT, bg_color TEXT, font_size INTEGER, text_opacity REAL, bg_opacity REAL, image_opacity REAL, position TEXT, margin INTEGER, image_size INTEGER, locked INTEGER NOT NULL DEFAULT 0)"
	)
	.execute(&pool)
	.await
	.unwrap();
	sqlx::query("INSERT OR IGNORE INTO watermark_defaults (id, locked) VALUES (1, 0)")
		.execute(&pool)
		.await
		.unwrap();
	pool
}

#[actix_web::test]
async fn settings_returns_ok_with_no_env_vars() {
	let pool = make_test_pool().await;
	let app = test::init_service(
		App::new()
			.app_data(web::Data::new(pool))
			.route("/api/settings", web::get().to(handlers::settings::get_settings)),
	)
	.await;

	let req = test::TestRequest::get().uri("/api/settings").to_request();
	let resp = test::call_service(&app, req).await;
	assert!(resp.status().is_success());

	let body: serde_json::Value = test::read_body_json(resp).await;
	assert_eq!(body["ollamaUrl"], "http://localhost:11434");
	assert_eq!(body["watermark"]["locked"], false);
}

#[actix_web::test]
async fn settings_save_and_reload() {
	let pool = make_test_pool().await;
	let app = test::init_service(
		App::new()
			.app_data(web::Data::new(pool))
			.route("/api/settings", web::get().to(handlers::settings::get_settings))
			.route("/api/settings", web::put().to(handlers::settings::save_settings)),
	)
	.await;

	// Save a custom Ollama URL
	let req = test::TestRequest::put()
		.uri("/api/settings")
		.set_json(serde_json::json!({ "ollamaUrl": "http://192.168.1.5:11434" }))
		.to_request();
	let resp = test::call_service(&app, req).await;
	assert!(resp.status().is_success());

	// Reload and verify
	let req = test::TestRequest::get().uri("/api/settings").to_request();
	let resp = test::call_service(&app, req).await;
	let body: serde_json::Value = test::read_body_json(resp).await;
	assert_eq!(body["ollamaUrl"], "http://192.168.1.5:11434");
}

#[actix_web::test]
async fn settings_watermark_defaults_persist() {
	let pool = make_test_pool().await;
	let app = test::init_service(
		App::new()
			.app_data(web::Data::new(pool))
			.route("/api/settings", web::get().to(handlers::settings::get_settings))
			.route("/api/settings", web::put().to(handlers::settings::save_settings)),
	)
	.await;

	let req = test::TestRequest::put()
		.uri("/api/settings")
		.set_json(serde_json::json!({
			"watermark": {
				"type": "text",
				"text": "© MyBrand",
				"color": "#ffffff",
				"locked": true
			}
		}))
		.to_request();
	test::call_service(&app, req).await;

	let req = test::TestRequest::get().uri("/api/settings").to_request();
	let resp = test::call_service(&app, req).await;
	let body: serde_json::Value = test::read_body_json(resp).await;
	assert_eq!(body["watermark"]["text"], "© MyBrand");
	assert_eq!(body["watermark"]["locked"], true);
}

// ── Watermark upload tests ────────────────────────────────────────────────────

#[actix_web::test]
async fn watermark_upload_unknown_session_returns_not_found() {
	let sessions = new_session_store();
	let app = test::init_service(
		App::new()
			.app_data(web::Data::new(sessions))
			.route(
				"/api/session/{session_id}/watermark",
				web::post().to(handlers::watermark::upload_watermark),
			),
	)
	.await;

	let req = test::TestRequest::post()
		.uri("/api/session/no-such-session/watermark")
		.insert_header(("content-type", "multipart/form-data; boundary=----b"))
		.set_payload("------b--")
		.to_request();

	// Without a valid session the handler should not panic — 4xx expected
	let resp = test::call_service(&app, req).await;
	assert!(resp.status().is_client_error(), "Expected 4xx, got {}", resp.status());
}

// ── GIF handler tests ─────────────────────────────────────────────────────────

#[actix_web::test]
async fn gif_unknown_session_returns_not_found() {
	let sessions = new_session_store();
	let app = test::init_service(
		App::new()
			.app_data(web::Data::new(sessions))
			.route(
				"/api/gif/{session_id}",
				web::post().to(handlers::gif::create_gif),
			),
	)
	.await;

	let req = test::TestRequest::post()
		.uri("/api/gif/nonexistent-session")
		.set_json(serde_json::json!({
			"start": 0.0,
			"end": 5.0,
			"quality": "medium",
			"processing": {}
		}))
		.to_request();

	let resp = test::call_service(&app, req).await;
	assert_eq!(resp.status(), 404);
}

// ── Processing options serialisation tests ────────────────────────────────────

#[actix_web::test]
async fn processing_options_deserialise_from_json() {
	let json = serde_json::json!({
		"crop": { "x": 0.1, "y": 0.1, "width": 0.8, "height": 0.8 },
		"maxWidth": 1280,
		"watermark": {
			"enabled": true,
			"type": "text",
			"text": "Test",
			"color": "#fff",
			"fontSize": 24,
			"position": "bottom-right"
		}
	});

	let opts: video_to_photo_api::models::processing::ProcessingOptions =
		serde_json::from_value(json).expect("should deserialise");

	let crop = opts.crop.unwrap();
	assert!((crop.width - 0.8).abs() < 1e-9);
	assert_eq!(opts.max_width, Some(1280));
	let wm = opts.watermark.unwrap();
	assert!(wm.enabled);
	assert_eq!(wm.text.as_deref(), Some("Test"));
}

#[actix_web::test]
async fn processing_options_empty_json_gives_defaults() {
	let json = serde_json::json!({});
	let opts: video_to_photo_api::models::processing::ProcessingOptions =
		serde_json::from_value(json).expect("should deserialise");
	assert!(opts.crop.is_none());
	assert!(opts.max_width.is_none());
	assert!(opts.watermark.is_none());
}
