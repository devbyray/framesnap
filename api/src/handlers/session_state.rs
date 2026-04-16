use actix_web::{web, HttpResponse, Responder};
use serde::{Deserialize, Serialize};
use sqlx::SqlitePool;

// ── Proposals ─────────────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct ScanProposal {
	pub id: String,
	pub timestamp: f64,
	pub score: i64,
	pub description: String,
	pub accepted: bool,
}

/// Row type for sqlx (accepted stored as INTEGER 0/1 in SQLite).
#[derive(sqlx::FromRow)]
struct ScanProposalRow {
	id: String,
	timestamp: f64,
	score: i64,
	description: String,
	accepted: i64,
}

#[derive(Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct SaveProposalsRequest {
	pub proposals: Vec<ScanProposal>,
}

/// GET /api/session/{session_id}/proposals
pub async fn get_proposals(
	pool: web::Data<SqlitePool>,
	path: web::Path<String>,
) -> impl Responder {
	let session_id = path.into_inner();

	let rows: Vec<ScanProposalRow> = sqlx::query_as(
		"SELECT id, timestamp, score, description, accepted \
		 FROM scan_proposals WHERE session_id = ? ORDER BY score DESC",
	)
	.bind(&session_id)
	.fetch_all(pool.get_ref())
	.await
	.unwrap_or_default();

	let proposals: Vec<ScanProposal> = rows
		.into_iter()
		.map(|r| ScanProposal {
			id: r.id,
			timestamp: r.timestamp,
			score: r.score,
			description: r.description,
			accepted: r.accepted != 0,
		})
		.collect();

	HttpResponse::Ok().json(proposals)
}

/// PUT /api/session/{session_id}/proposals — replaces all proposals for the session.
pub async fn save_proposals(
	pool: web::Data<SqlitePool>,
	path: web::Path<String>,
	body: web::Json<SaveProposalsRequest>,
) -> impl Responder {
	let session_id = path.into_inner();

	let mut tx = match pool.begin().await {
		Ok(t) => t,
		Err(e) => return HttpResponse::InternalServerError().body(e.to_string()),
	};

	if let Err(e) = sqlx::query("DELETE FROM scan_proposals WHERE session_id = ?")
		.bind(&session_id)
		.execute(&mut *tx)
		.await
	{
		return HttpResponse::InternalServerError().body(e.to_string());
	}

	for p in &body.proposals {
		if let Err(e) = sqlx::query(
			"INSERT INTO scan_proposals (session_id, id, timestamp, score, description, accepted) \
			 VALUES (?, ?, ?, ?, ?, ?)",
		)
		.bind(&session_id)
		.bind(&p.id)
		.bind(p.timestamp)
		.bind(p.score)
		.bind(&p.description)
		.bind(if p.accepted { 1_i64 } else { 0_i64 })
		.execute(&mut *tx)
		.await
		{
			return HttpResponse::InternalServerError().body(e.to_string());
		}
	}

	if let Err(e) = tx.commit().await {
		return HttpResponse::InternalServerError().body(e.to_string());
	}

	HttpResponse::Ok().json(serde_json::json!({ "ok": true }))
}

/// DELETE /api/session/{session_id}/proposals
pub async fn delete_proposals(
	pool: web::Data<SqlitePool>,
	path: web::Path<String>,
) -> impl Responder {
	let session_id = path.into_inner();
	let _ = sqlx::query("DELETE FROM scan_proposals WHERE session_id = ?")
		.bind(&session_id)
		.execute(pool.get_ref())
		.await;
	HttpResponse::Ok().json(serde_json::json!({ "ok": true }))
}

// ── GIF Slots ─────────────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Clone, Debug, sqlx::FromRow)]
#[serde(rename_all = "camelCase")]
pub struct GifSlotRow {
	pub id: String,
	pub start: f64,
	pub end: f64,
	pub quality: String,
}

#[derive(Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct SaveGifSlotsRequest {
	pub slots: Vec<GifSlotRow>,
}

/// GET /api/session/{session_id}/gif-slots
pub async fn get_gif_slots(
	pool: web::Data<SqlitePool>,
	path: web::Path<String>,
) -> impl Responder {
	let session_id = path.into_inner();

	let slots: Vec<GifSlotRow> = sqlx::query_as(
		"SELECT id, start, end, quality FROM gif_slots WHERE session_id = ? ORDER BY start ASC",
	)
	.bind(&session_id)
	.fetch_all(pool.get_ref())
	.await
	.unwrap_or_default();

	HttpResponse::Ok().json(slots)
}

/// PUT /api/session/{session_id}/gif-slots — replaces all slots for the session.
pub async fn save_gif_slots(
	pool: web::Data<SqlitePool>,
	path: web::Path<String>,
	body: web::Json<SaveGifSlotsRequest>,
) -> impl Responder {
	let session_id = path.into_inner();

	let mut tx = match pool.begin().await {
		Ok(t) => t,
		Err(e) => return HttpResponse::InternalServerError().body(e.to_string()),
	};

	if let Err(e) = sqlx::query("DELETE FROM gif_slots WHERE session_id = ?")
		.bind(&session_id)
		.execute(&mut *tx)
		.await
	{
		return HttpResponse::InternalServerError().body(e.to_string());
	}

	for slot in &body.slots {
		if let Err(e) = sqlx::query(
			"INSERT INTO gif_slots (session_id, id, start, end, quality) VALUES (?, ?, ?, ?, ?)",
		)
		.bind(&session_id)
		.bind(&slot.id)
		.bind(slot.start)
		.bind(slot.end)
		.bind(&slot.quality)
		.execute(&mut *tx)
		.await
		{
			return HttpResponse::InternalServerError().body(e.to_string());
		}
	}

	if let Err(e) = tx.commit().await {
		return HttpResponse::InternalServerError().body(e.to_string());
	}

	HttpResponse::Ok().json(serde_json::json!({ "ok": true }))
}

/// DELETE /api/session/{session_id}/gif-slots/{slot_id}
pub async fn delete_gif_slot(
	pool: web::Data<SqlitePool>,
	path: web::Path<(String, String)>,
) -> impl Responder {
	let (session_id, slot_id) = path.into_inner();
	let _ = sqlx::query("DELETE FROM gif_slots WHERE session_id = ? AND id = ?")
		.bind(&session_id)
		.bind(&slot_id)
		.execute(pool.get_ref())
		.await;
	HttpResponse::Ok().json(serde_json::json!({ "ok": true }))
}
