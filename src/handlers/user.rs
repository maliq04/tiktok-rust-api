use axum::{
    extract::State,
    http::{header::AUTHORIZATION, HeaderMap, StatusCode},
    Json,
};
use jsonwebtoken::{decode, DecodingKey, Validation};
use serde::{Deserialize, Serialize};
use sqlx::MySqlPool;

#[derive(Deserialize)]
struct Claims {
    sub: String,
    role: String,
    #[allow(dead_code)]
    exp: usize,
}

#[derive(Serialize)]
pub struct OverviewUser {
    pub id: u64,
    pub username: String,
    pub email: String,
    pub role: String,
}

#[derive(Serialize)]
pub struct OverviewMetrics {
    pub total_requests: u64,
    pub successful_requests: u64,
    pub failed_requests: u64,
    pub active_api_keys: u64,
    pub metrics_ready: bool,
}

#[derive(Serialize)]
pub struct OverviewActivityItem {
    pub timestamp: String,
    pub endpoint: String,
    pub status: u16,
    pub summary: String,
}

#[derive(Serialize)]
pub struct OverviewResponse {
    pub success: bool,
    pub message: String,
    pub user: Option<OverviewUser>,
    pub metrics: Option<OverviewMetrics>,
    pub recent_activity: Vec<OverviewActivityItem>,
}

fn unauthorized_overview(message: &str) -> (StatusCode, Json<OverviewResponse>) {
    (
        StatusCode::UNAUTHORIZED,
        Json(OverviewResponse {
            success: false,
            message: message.to_string(),
            user: None,
            metrics: None,
            recent_activity: Vec::new(),
        }),
    )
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

pub async fn get_overview(
    State(db): State<MySqlPool>,
    headers: HeaderMap,
) -> (StatusCode, Json<OverviewResponse>) {
    let token = match extract_bearer_token(&headers) {
        Some(token) => token,
        None => return unauthorized_overview("Sesi tidak ditemukan. Silakan login kembali."),
    };

    let secret = match std::env::var("JWT_SECRET") {
        Ok(secret) if secret.len() >= 32 => secret,
        _ => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(OverviewResponse {
                    success: false,
                    message: "Konfigurasi JWT_SECRET belum benar.".to_string(),
                    user: None,
                    metrics: None,
                    recent_activity: Vec::new(),
                }),
            );
        }
    };

    let token_data = match decode::<Claims>(
        token,
        &DecodingKey::from_secret(secret.as_bytes()),
        &Validation::default(),
    ) {
        Ok(data) => data,
        Err(_) => return unauthorized_overview("Sesi telah berakhir atau token tidak valid."),
    };

    let user_id: u64 = match token_data.claims.sub.parse() {
        Ok(id) => id,
        Err(_) => return unauthorized_overview("Identitas token tidak valid."),
    };

    let user_row = sqlx::query_as::<_, (u64, String, String, String)>(
        "SELECT id, username, email, role FROM users WHERE id = ?",
    )
    .bind(user_id)
    .fetch_optional(&db)
    .await;

    let (id, username, email, role) = match user_row {
        Ok(Some(row)) => row,
        Ok(None) => return unauthorized_overview("Akun tidak ditemukan."),
        Err(_) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(OverviewResponse {
                    success: false,
                    message: "Gagal memuat data akun dari database.".to_string(),
                    user: None,
                    metrics: None,
                    recent_activity: Vec::new(),
                }),
            );
        }
    };

    let resolved_role = if role.is_empty() {
        token_data.claims.role
    } else {
        role
    };

    (
        StatusCode::OK,
        Json(OverviewResponse {
            success: true,
            message: "Overview berhasil dimuat.".to_string(),
            user: Some(OverviewUser {
                id,
                username,
                email,
                role: resolved_role,
            }),
            metrics: Some(OverviewMetrics {
                total_requests: 0,
                successful_requests: 0,
                failed_requests: 0,
                active_api_keys: 0,
                metrics_ready: false,
            }),
            recent_activity: Vec::new(),
        }),
    )
}
