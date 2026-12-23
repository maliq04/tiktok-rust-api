use axum::{
    extract::{Path, State},
    http::{header::AUTHORIZATION, HeaderMap, StatusCode},
    Json,
};
use chrono::Utc;
use rand::Rng;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use sqlx::MySqlPool;

// ================================
// AUTH UTILITY
// ================================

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

// ================================
// MODELS
// ================================

#[derive(Serialize)]
pub struct ApiKeyItem {
    pub id: u64,
    pub label: String,
    pub key_prefix: String,
    pub is_active: bool,
    pub created_at: String,
    pub last_used_at: Option<String>,
}

#[derive(Deserialize)]
pub struct CreateApiKeyRequest {
    pub label: String,
}

#[derive(Deserialize)]
pub struct UpdateApiKeyRequest {
    pub is_active: bool,
}

// ================================
// GENERATE KEY
// ================================

fn generate_api_key() -> String {
    let bytes: Vec<u8> = (0..32).map(|_| rand::thread_rng().gen::<u8>()).collect();
    format!("tdk_{}", hex::encode(bytes))
}

fn hash_api_key(key: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(key.as_bytes());
    hex::encode(hasher.finalize())
}

// ================================
// HANDLERS
// ================================

/// GET /api/user/api-keys
pub async fn list_api_keys(
    State(db): State<MySqlPool>,
    headers: HeaderMap,
) -> (StatusCode, Json<serde_json::Value>) {
    let token = match extract_bearer_token(&headers) {
        Some(t) => t,
        None => return api_error(StatusCode::UNAUTHORIZED, "Sesi tidak ditemukan."),
    };
    let user_id = match verify_token(token) {
        Some(id) => id,
        None => return api_error(StatusCode::UNAUTHORIZED, "Token tidak valid."),
    };

    let rows = sqlx::query_as::<_, (u64, String, String, bool, chrono::NaiveDateTime, Option<chrono::NaiveDateTime>)>(
        "SELECT id, label, key_prefix, is_active, created_at, last_used_at
         FROM api_keys WHERE user_id = ? ORDER BY created_at DESC"
    )
    .bind(user_id)
    .fetch_all(&db)
    .await;

    match rows {
        Ok(rows) => {
            let items: Vec<ApiKeyItem> = rows
                .into_iter()
                .map(|(id, label, key_prefix, is_active, created_at, last_used_at)| ApiKeyItem {
                    id,
                    label,
                    key_prefix,
                    is_active,
                    created_at: created_at.format("%Y-%m-%d %H:%M:%S").to_string(),
                    last_used_at: last_used_at.map(|dt| dt.format("%Y-%m-%d %H:%M:%S").to_string()),
                })
                .collect();

            (
                StatusCode::OK,
                Json(serde_json::json!({ "success": true, "data": items })),
            )
        }
        Err(e) => {
            eprintln!("❌ list_api_keys error: {:?}", e);
            api_error(StatusCode::INTERNAL_SERVER_ERROR, "Gagal memuat API Keys.")
        }
    }
}

/// POST /api/user/api-keys
pub async fn create_api_key(
    State(db): State<MySqlPool>,
    headers: HeaderMap,
    Json(payload): Json<CreateApiKeyRequest>,
) -> (StatusCode, Json<serde_json::Value>) {
    let token = match extract_bearer_token(&headers) {
        Some(t) => t,
        None => return api_error(StatusCode::UNAUTHORIZED, "Sesi tidak ditemukan."),
    };
    let user_id = match verify_token(token) {
        Some(id) => id,
        None => return api_error(StatusCode::UNAUTHORIZED, "Token tidak valid."),
    };

    let label = payload.label.trim().to_string();
    if label.is_empty() || label.len() > 100 {
        return api_error(StatusCode::BAD_REQUEST, "Label harus 1-100 karakter.");
    }

    // Max 10 API keys per user
    let count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM api_keys WHERE user_id = ?")
        .bind(user_id)
        .fetch_one(&db)
        .await
        .unwrap_or(0);

    if count >= 10 {
        return api_error(StatusCode::BAD_REQUEST, "Maksimal 10 API Key per akun.");
    }

    let raw_key = generate_api_key();
    let key_hash = hash_api_key(&raw_key);
    let key_prefix = raw_key[..12].to_string(); // "tdk_" + 8 hex chars
    let now = Utc::now().naive_utc();

    let result = sqlx::query(
        "INSERT INTO api_keys (user_id, label, key_hash, key_prefix, is_active, created_at)
         VALUES (?, ?, ?, ?, true, ?)",
    )
    .bind(user_id)
    .bind(&label)
    .bind(&key_hash)
    .bind(&key_prefix)
    .bind(now)
    .execute(&db)
    .await;

    match result {
        Ok(r) => (
            StatusCode::CREATED,
            Json(serde_json::json!({
                "success": true,
                "message": "API Key berhasil dibuat. Simpan key ini sekarang — tidak akan ditampilkan lagi.",
                "key": raw_key,
                "id": r.last_insert_id(),
                "label": label,
                "key_prefix": key_prefix
            })),
        ),
        Err(e) => {
            eprintln!("❌ create_api_key error: {:?}", e);
            api_error(StatusCode::INTERNAL_SERVER_ERROR, "Gagal membuat API Key.")
        }
    }
}

/// PATCH /api/user/api-keys/:id
pub async fn update_api_key(
    State(db): State<MySqlPool>,
    headers: HeaderMap,
    Path(key_id): Path<u64>,
    Json(payload): Json<UpdateApiKeyRequest>,
) -> (StatusCode, Json<serde_json::Value>) {
    let token = match extract_bearer_token(&headers) {
        Some(t) => t,
        None => return api_error(StatusCode::UNAUTHORIZED, "Sesi tidak ditemukan."),
    };
    let user_id = match verify_token(token) {
        Some(id) => id,
        None => return api_error(StatusCode::UNAUTHORIZED, "Token tidak valid."),
    };

    let result = sqlx::query(
        "UPDATE api_keys SET is_active = ? WHERE id = ? AND user_id = ?",
    )
    .bind(payload.is_active)
    .bind(key_id)
    .bind(user_id)
    .execute(&db)
    .await;

    match result {
        Ok(r) if r.rows_affected() > 0 => (
            StatusCode::OK,
            Json(serde_json::json!({ "success": true, "message": "Status API Key diperbarui." })),
        ),
        Ok(_) => api_error(StatusCode::NOT_FOUND, "API Key tidak ditemukan."),
        Err(e) => {
            eprintln!("❌ update_api_key error: {:?}", e);
            api_error(StatusCode::INTERNAL_SERVER_ERROR, "Gagal memperbarui API Key.")
        }
    }
}

/// DELETE /api/user/api-keys/:id
pub async fn delete_api_key(
    State(db): State<MySqlPool>,
    headers: HeaderMap,
    Path(key_id): Path<u64>,
) -> (StatusCode, Json<serde_json::Value>) {
    let token = match extract_bearer_token(&headers) {
        Some(t) => t,
        None => return api_error(StatusCode::UNAUTHORIZED, "Sesi tidak ditemukan."),
    };
    let user_id = match verify_token(token) {
        Some(id) => id,
        None => return api_error(StatusCode::UNAUTHORIZED, "Token tidak valid."),
    };

    let result = sqlx::query("DELETE FROM api_keys WHERE id = ? AND user_id = ?")
        .bind(key_id)
        .bind(user_id)
        .execute(&db)
        .await;

    match result {
        Ok(r) if r.rows_affected() > 0 => (
            StatusCode::OK,
            Json(serde_json::json!({ "success": true, "message": "API Key berhasil dihapus." })),
        ),
        Ok(_) => api_error(StatusCode::NOT_FOUND, "API Key tidak ditemukan."),
        Err(e) => {
            eprintln!("❌ delete_api_key error: {:?}", e);
            api_error(StatusCode::INTERNAL_SERVER_ERROR, "Gagal menghapus API Key.")
        }
    }
}
