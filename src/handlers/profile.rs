use axum::{
    extract::State,
    http::{header::AUTHORIZATION, HeaderMap, StatusCode},
    Json,
};
use argon2::{
    password_hash::{PasswordHash, PasswordHasher, SaltString},
    Argon2, PasswordVerifier,
};
use rand::rngs::OsRng;
use serde::Deserialize;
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

// ================================
// UPDATE USERNAME
// ================================

#[derive(Deserialize)]
pub struct UpdateUsernameRequest {
    pub username: String,
}

/// PATCH /api/user/profile/username
pub async fn update_username(
    State(db): State<MySqlPool>,
    headers: HeaderMap,
    Json(payload): Json<UpdateUsernameRequest>,
) -> (StatusCode, Json<serde_json::Value>) {
    let token = match extract_bearer_token(&headers) {
        Some(t) => t,
        None => return api_error(StatusCode::UNAUTHORIZED, "Sesi tidak ditemukan."),
    };
    let user_id = match verify_token(token) {
        Some(id) => id,
        None => return api_error(StatusCode::UNAUTHORIZED, "Token tidak valid."),
    };

    let username = payload.username.trim().to_string();
    if username.len() < 3 || username.len() > 50 {
        return api_error(StatusCode::BAD_REQUEST, "Username harus 3-50 karakter.");
    }

    let result = sqlx::query("UPDATE users SET username = ? WHERE id = ?")
        .bind(&username)
        .bind(user_id)
        .execute(&db)
        .await;

    match result {
        Ok(r) if r.rows_affected() > 0 => (
            StatusCode::OK,
            Json(serde_json::json!({
                "success": true,
                "message": "Username berhasil diperbarui.",
                "username": username
            })),
        ),
        Ok(_) => api_error(StatusCode::NOT_FOUND, "Akun tidak ditemukan."),
        Err(sqlx::Error::Database(err)) if err.code().as_deref() == Some("1062") => {
            api_error(StatusCode::CONFLICT, "Username sudah digunakan.")
        }
        Err(e) => {
            eprintln!("❌ update_username error: {:?}", e);
            api_error(StatusCode::INTERNAL_SERVER_ERROR, "Gagal memperbarui username.")
        }
    }
}

// ================================
// CHANGE PASSWORD
// ================================

#[derive(Deserialize)]
pub struct ChangePasswordRequest {
    pub current_password: String,
    pub new_password: String,
}

/// POST /api/user/security/change-password
pub async fn change_password(
    State(db): State<MySqlPool>,
    headers: HeaderMap,
    Json(payload): Json<ChangePasswordRequest>,
) -> (StatusCode, Json<serde_json::Value>) {
    let token = match extract_bearer_token(&headers) {
        Some(t) => t,
        None => return api_error(StatusCode::UNAUTHORIZED, "Sesi tidak ditemukan."),
    };
    let user_id = match verify_token(token) {
        Some(id) => id,
        None => return api_error(StatusCode::UNAUTHORIZED, "Token tidak valid."),
    };

    if payload.new_password.len() < 8 {
        return api_error(StatusCode::BAD_REQUEST, "Password baru minimal 8 karakter.");
    }

    if payload.current_password == payload.new_password {
        return api_error(
            StatusCode::BAD_REQUEST,
            "Password baru tidak boleh sama dengan password lama.",
        );
    }

    let row = sqlx::query_as::<_, (String,)>(
        "SELECT password_hash FROM users WHERE id = ?",
    )
    .bind(user_id)
    .fetch_optional(&db)
    .await;

    let password_hash = match row {
        Ok(Some((hash,))) => hash,
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "Akun tidak ditemukan."),
        Err(e) => {
            eprintln!("❌ change_password db error: {:?}", e);
            return api_error(StatusCode::INTERNAL_SERVER_ERROR, "Gagal memuat data akun.");
        }
    };

    let parsed_hash = match PasswordHash::new(&password_hash) {
        Ok(h) => h,
        Err(_) => {
            return api_error(StatusCode::INTERNAL_SERVER_ERROR, "Data password tidak valid.")
        }
    };

    if Argon2::default()
        .verify_password(payload.current_password.as_bytes(), &parsed_hash)
        .is_err()
    {
        return api_error(StatusCode::UNAUTHORIZED, "Password saat ini salah.");
    }

    let salt = SaltString::generate(&mut OsRng);
    let new_hash = match Argon2::default()
        .hash_password(payload.new_password.as_bytes(), &salt)
    {
        Ok(h) => h.to_string(),
        Err(_) => {
            return api_error(StatusCode::INTERNAL_SERVER_ERROR, "Gagal mengamankan password.")
        }
    };

    let update = sqlx::query("UPDATE users SET password_hash = ? WHERE id = ?")
        .bind(&new_hash)
        .bind(user_id)
        .execute(&db)
        .await;

    match update {
        Ok(_) => (
            StatusCode::OK,
            Json(serde_json::json!({
                "success": true,
                "message": "Password berhasil diubah. Silakan login kembali."
            })),
        ),
        Err(e) => {
            eprintln!("❌ change_password update error: {:?}", e);
            api_error(StatusCode::INTERNAL_SERVER_ERROR, "Gagal menyimpan password baru.")
        }
    }
}
