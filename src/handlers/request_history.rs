use axum::{
    extract::{Query, State},
    http::{header::AUTHORIZATION, HeaderMap, StatusCode},
    Json,
};
use serde::{Deserialize, Serialize};
use sqlx::MySqlPool;

#[derive(serde::Deserialize)]
struct Claims {
    sub: String,
    #[allow(dead_code)]
    role: String,
    #[allow(dead_code)]
    exp: usize,
}

fn extract_bearer_token(headers: &HeaderMap) -> Option<&str> {
    let raw = headers.get(AUTHORIZATION)?.to_str().ok()?;
    let trimmed = raw.trim();
    trimmed
        .strip_prefix("Bearer ")
        .or_else(|| trimmed.strip_prefix("bearer "))
        .map(str::trim)
        .filter(|t| !t.is_empty())
}

fn verify_token(token: &str) -> Option<u64> {
    let secret = std::env::var("JWT_SECRET").ok().filter(|s| s.len() >= 32)?;
    let token_data = jsonwebtoken::decode::<Claims>(
        token,
        &jsonwebtoken::DecodingKey::from_secret(secret.as_bytes()),
        &jsonwebtoken::Validation::default(),
    )
    .ok()?;
    token_data.claims.sub.parse().ok()
}

fn api_error(status: StatusCode, message: &str) -> (StatusCode, Json<serde_json::Value>) {
    (
        status,
        Json(serde_json::json!({ "success": false, "message": message })),
    )
}

#[derive(Serialize)]
pub struct HistoryItem {
    pub id: u64,
    pub endpoint: String,
    pub http_status: u16,
    pub duration_ms: u32,
    pub summary: String,
    pub created_at: String,
}

#[derive(Deserialize)]
pub struct HistoryQuery {
    pub page: Option<u64>,
    pub per_page: Option<u64>,
}

/// GET /api/user/request-history
pub async fn get_request_history(
    State(db): State<MySqlPool>,
    headers: HeaderMap,
    Query(query): Query<HistoryQuery>,
) -> (StatusCode, Json<serde_json::Value>) {
    let token = match extract_bearer_token(&headers) {
        Some(t) => t,
        None => return api_error(StatusCode::UNAUTHORIZED, "Sesi tidak ditemukan."),
    };
    let user_id = match verify_token(token) {
        Some(id) => id,
        None => return api_error(StatusCode::UNAUTHORIZED, "Token tidak valid."),
    };

    let page = query.page.unwrap_or(1).max(1);
    let per_page = query.per_page.unwrap_or(20).min(100);
    let offset = (page - 1) * per_page;

    let total: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM request_logs WHERE user_id = ?")
            .bind(user_id)
            .fetch_one(&db)
            .await
            .unwrap_or(0);

    let rows = sqlx::query_as::<_, (u64, String, u16, u32, String, chrono::NaiveDateTime)>(
        "SELECT id, endpoint, http_status, duration_ms, summary, created_at
         FROM request_logs
         WHERE user_id = ?
         ORDER BY created_at DESC
         LIMIT ? OFFSET ?",
    )
    .bind(user_id)
    .bind(per_page)
    .bind(offset)
    .fetch_all(&db)
    .await;

    match rows {
        Ok(rows) => {
            let items: Vec<HistoryItem> = rows
                .into_iter()
                .map(|(id, endpoint, http_status, duration_ms, summary, created_at)| {
                    HistoryItem {
                        id,
                        endpoint,
                        http_status,
                        duration_ms,
                        summary,
                        created_at: created_at.format("%Y-%m-%d %H:%M:%S").to_string(),
                    }
                })
                .collect();

            (
                StatusCode::OK,
                Json(serde_json::json!({
                    "success": true,
                    "data": items,
                    "pagination": {
                        "total": total,
                        "page": page,
                        "per_page": per_page,
                        "total_pages": ((total as f64) / (per_page as f64)).ceil() as u64
                    }
                })),
            )
        }
        Err(e) => {
            eprintln!("❌ get_request_history error: {:?}", e);
            api_error(StatusCode::INTERNAL_SERVER_ERROR, "Gagal memuat riwayat request.")
        }
    }
}
