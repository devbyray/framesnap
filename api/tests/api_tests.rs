/// Integration tests for the video-to-photo API handlers.
/// These use actix-web's test utilities to exercise each route.
use actix_web::{test, web, App};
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
