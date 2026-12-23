
use axum::{
    extract::State,
    http::StatusCode,
    Json,
};

use chrono::{Duration, Utc};

use rand::{thread_rng, Rng};
use rand::rngs::OsRng;

use serde::{Deserialize, Serialize};

use sha2::{Digest, Sha256};

use sqlx::MySqlPool;

use argon2::{
    password_hash::{PasswordHash, PasswordHasher, SaltString},
    Argon2,
    PasswordVerifier,
};

use jsonwebtoken::{
    encode,
    EncodingKey,
    Header,
};

#[derive(Deserialize)]
pub struct RegisterRequest {
    pub username: String,
    pub email: String,
    pub password: String,
}

#[derive(Deserialize)]
pub struct VerifyRequest {
    pub email: String,
    pub otp: String,
}

#[derive(Deserialize)]
pub struct ResendOtpRequest {
    pub email: String,
}

#[derive(Serialize)]
pub struct ApiResponse {
    pub success: bool,
    pub message: String,
}

fn response(
    status: StatusCode,
    success: bool,
    message: &str,
) -> (StatusCode, Json<ApiResponse>) {
    (
        status,
        Json(ApiResponse {
            success,
            message: message.to_string(),
        }),
    )
}

// ================================
// OTP UTILITY
// ================================

fn generate_otp() -> String {
    thread_rng().gen_range(100000..=999999).to_string()
}

fn hash_otp(otp: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(otp.as_bytes());
    hex::encode(hasher.finalize())
}

// ================================
// REGISTER
// ================================

pub async fn register(
    State(db): State<MySqlPool>,
    Json(payload): Json<RegisterRequest>,
) -> (StatusCode, Json<ApiResponse>) {

    let username = payload.username.trim();
    let email = payload.email.trim().to_lowercase();

    if username.len() < 3 || username.len() > 50 {
        return response(
            StatusCode::BAD_REQUEST,
            false,
            "Username harus 3-50 karakter.",
        );
    }

    if !email.contains('@') || email.len() > 100 {
        return response(
            StatusCode::BAD_REQUEST,
            false,
            "Format email tidak valid.",
        );
    }

    if payload.password.len() < 8 {
        return response(
            StatusCode::BAD_REQUEST,
            false,
            "Password minimal 8 karakter.",
        );
    }

    // Hash password
    let salt = SaltString::generate(&mut OsRng);

    let password_hash = match Argon2::default()
        .hash_password(payload.password.as_bytes(), &salt)
    {
        Ok(hash) => hash.to_string(),
        Err(_) => {
            return response(
                StatusCode::INTERNAL_SERVER_ERROR,
                false,
                "Gagal mengamankan password.",
            );
        }
    };

    // Cek apakah email sudah ada di database
    let existing_user = sqlx::query_as::<_, (u64, Option<chrono::NaiveDateTime>)>(
        "SELECT id, email_verified_at FROM users WHERE email = ?"
    )
    .bind(&email)
    .fetch_optional(&db)
    .await;

    let user_id = match existing_user {
        Ok(Some((_, Some(_)))) => {
            return response(
                StatusCode::CONFLICT,
                false,
                "Email sudah terdaftar. Silakan login.",
            );
        }
        Ok(Some((existing_id, None))) => {
            // Akun belum diverifikasi: perbarui username dan password_hash agar dapat mengirim ulang OTP
            let update_result = sqlx::query(
                "UPDATE users SET username = ?, password_hash = ? WHERE id = ?"
            )
            .bind(username)
            .bind(&password_hash)
            .bind(existing_id)
            .execute(&db)
            .await;

            match update_result {
                Ok(_) => {
                    eprintln!("✅ Unverified user updated in DB: id={}, email={}", existing_id, email);
                    existing_id
                }
                Err(sqlx::Error::Database(err))
                    if err.code().as_deref() == Some("1062") =>
                {
                    return response(
                        StatusCode::CONFLICT,
                        false,
                        "Username sudah digunakan.",
                    );
                }
                Err(e) => {
                    eprintln!("❌ Failed to update unverified user: {:?}", e);
                    return response(
                        StatusCode::INTERNAL_SERVER_ERROR,
                        false,
                        "Gagal memperbarui akun.",
                    );
                }
            }
        }
        Ok(None) => {
            // Simpan user baru. Role tidak diambil dari input pengguna.
            let result = sqlx::query(
                "INSERT INTO users (username, email, password_hash, role)
                 VALUES (?, ?, ?, 'user')"
            )
            .bind(username)
            .bind(&email)
            .bind(&password_hash)
            .execute(&db)
            .await;

            match result {
                Ok(result) => {
                    let id = result.last_insert_id();
                    eprintln!("✅ User created in DB: id={}, email={}", id, email);
                    id
                }

                Err(sqlx::Error::Database(err))
                    if err.code().as_deref() == Some("1062") =>
                {
                    return response(
                        StatusCode::CONFLICT,
                        false,
                        "Username atau email sudah digunakan.",
                    );
                }

                Err(e) => {
                    eprintln!("❌ Failed to create user: {:?}", e);
                    return response(
                        StatusCode::INTERNAL_SERVER_ERROR,
                        false,
                        "Gagal membuat akun.",
                    );
                }
            }
        }
        Err(e) => {
            eprintln!("❌ Failed to check existing user: {:?}", e);
            return response(
                StatusCode::INTERNAL_SERVER_ERROR,
                false,
                "Gagal memeriksa data akun.",
            );
        }
    };

    // Verify user exists in DB immediately after creation
    let check_user = sqlx::query("SELECT id, email FROM users WHERE id = ?")
        .bind(user_id)
        .fetch_optional(&db)
        .await;
    eprintln!("🔍 Verify user in DB after creation: {:?}", check_user.is_ok());

    // Buat OTP
    let otp = generate_otp();
    let otp_hash = hash_otp(&otp);
    let expires_at = Utc::now().naive_utc() + Duration::minutes(5);

    println!("📱 OTP baru untuk user {}: {}", user_id, otp);

    // Hapus OTP lama jika ada (fallback kasus user daftar lagian)
    let _ = sqlx::query("DELETE FROM email_verifications WHERE user_id = ?")
        .bind(user_id)
        .execute(&db)
        .await;

    let verification = sqlx::query(
        "INSERT INTO email_verifications
         (user_id, otp_hash, expires_at)
         VALUES (?, ?, ?)"
    )
    .bind(user_id)
    .bind(otp_hash)
    .bind(expires_at)
    .execute(&db)
    .await;

    if verification.is_err() {
        return response(
            StatusCode::INTERNAL_SERVER_ERROR,
            false,
            "Akun dibuat, tetapi OTP gagal disiapkan.",
        );
    }

    // Kirim OTP ke Gmail
    println!("🔄 Mengirim OTP ke email: {}", email);

    match crate::utils::email::send_otp_email(&email, &otp).await {
        Ok(_) => {
            println!("✅ OTP SUKSES dikirim ke: {}", email);
        }
        Err(e) => {
            eprintln!("❌ GAGAL MENGIRIM OTP ke {}: {:?}", email, e);

            return response(
                StatusCode::INTERNAL_SERVER_ERROR,
                false,
                "Akun dibuat, tetapi email OTP gagal dikirim. Periksa konfigurasi server atau masalah koneksi internet.",
            );
        }
    }

    response(
        StatusCode::CREATED,
        true,
        "Registrasi berhasil. Silakan periksa email untuk kode OTP.",
    )
}

pub async fn verify_email(
    State(db): State<MySqlPool>,
    Json(payload): Json<VerifyRequest>,
) -> (StatusCode, Json<ApiResponse>) {

    let email = payload.email.trim().to_lowercase();
    let otp = payload.otp.trim();

    if otp.len() != 6 || !otp.chars().all(|c| c.is_ascii_digit()) {
        return response(
            StatusCode::BAD_REQUEST,
            false,
            "Kode OTP harus 6 digit.",
        );
    }

    let user = sqlx::query_as::<_, (u64,)>(
        "SELECT id FROM users WHERE email = ?"
    )
    .bind(&email)
    .fetch_optional(&db)
    .await;

    let user_id = match user {
        Ok(Some((id,))) => id,
        _ => {
            return response(
                StatusCode::NOT_FOUND,
                false,
                "Akun tidak ditemukan.",
            );
        }
    };

    let verification = sqlx::query_as::<_, (u64, String, chrono::NaiveDateTime, i32)>(
        "SELECT id, otp_hash, expires_at, attempts
         FROM email_verifications
         WHERE user_id = ? AND verified_at IS NULL
         ORDER BY id DESC
         LIMIT 1"
    )
    .bind(user_id)
    .fetch_optional(&db)
    .await;

    let (verification_id, saved_hash, expires_at, attempts) =
        match verification {
            Ok(Some(data)) => data,
            _ => {
                eprintln!("❌ OTP tidak ditemukan untuk user_id: {}", user_id);
                return response(
                    StatusCode::BAD_REQUEST,
                    false,
                    "OTP tidak ditemukan. Silakan minta OTP baru.",
                );
            }
        };

    println!("🔍 OTP ditemukan untuk user_id: {} (attempts: {})", user_id, attempts);

    if attempts >= 5 {
        return response(
            StatusCode::TOO_MANY_REQUESTS,
            false,
            "⚠️ Banyak percobaan OTP salah. Silakan minta OTP baru.",
        );
    }

    if Utc::now().naive_utc() > expires_at {
        return response(
            StatusCode::BAD_REQUEST,
            false,
            "⚠️ OTP sudah kedaluwarsa. Silakan minta OTP baru.",
        );
    }

    if hash_otp(otp) != saved_hash {
        let _ = sqlx::query(
            "UPDATE email_verifications
             SET attempts = attempts + 1
             WHERE id = ?"
        )
        .bind(verification_id)
        .execute(&db)
        .await;

        return response(
            StatusCode::BAD_REQUEST,
            false,
            "Kode OTP salah.",
        );
    }

    let mut tx = match db.begin().await {
        Ok(tx) => tx,
        Err(_) => {
            return response(
                StatusCode::INTERNAL_SERVER_ERROR,
                false,
                "Gagal memproses verifikasi.",
            );
        }
    };

    let update_otp = sqlx::query(
        "UPDATE email_verifications
         SET verified_at = NOW()
         WHERE id = ? AND verified_at IS NULL"
    )
    .bind(verification_id)
    .execute(&mut *tx)
    .await;

    let update_user = sqlx::query(
        "UPDATE users SET email_verified_at = NOW()
         WHERE id = ?"
    )
    .bind(user_id)
    .execute(&mut *tx)
    .await;

    if update_otp.is_err() || update_user.is_err() {
        let _ = tx.rollback().await;

        return response(
            StatusCode::INTERNAL_SERVER_ERROR,
            false,
            "Gagal menyimpan verifikasi email.",
        );
    }

    if tx.commit().await.is_err() {
        return response(
            StatusCode::INTERNAL_SERVER_ERROR,
            false,
            "Gagal menyelesaikan verifikasi.",
        );
    }

    response(
        StatusCode::OK,
        true,
        "Email berhasil diverifikasi. Silakan login.",
    )
}

pub async fn resend_otp(
    State(db): State<MySqlPool>,
    Json(payload): Json<ResendOtpRequest>,
) -> (StatusCode, Json<ApiResponse>) {

    let email = payload.email.trim().to_lowercase();

    let user = sqlx::query_as::<_, (u64, Option<chrono::NaiveDateTime>)>(
        "SELECT id, email_verified_at FROM users WHERE email = ?"
    )
    .bind(&email)
    .fetch_optional(&db)
    .await;

    let (user_id, verified_at) = match user {
        Ok(Some(data)) => data,
        _ => {
            return response(
                StatusCode::NOT_FOUND,
                false,
                "Akun tidak ditemukan.",
            );
        }
    };

    if verified_at.is_some() {
        return response(
            StatusCode::BAD_REQUEST,
            false,
            "Email sudah diverifikasi.",
        );
    }

    let otp = generate_otp();
    let otp_hash = hash_otp(&otp);
    let expires_at = Utc::now().naive_utc() + Duration::minutes(5);

    let _ = sqlx::query(
        "DELETE FROM email_verifications WHERE user_id = ? AND verified_at IS NULL"
    )
    .bind(user_id)
    .execute(&db)
    .await;

    let result = sqlx::query(
        "INSERT INTO email_verifications
         (user_id, otp_hash, expires_at)
         VALUES (?, ?, ?)"
    )
    .bind(user_id)
    .bind(otp_hash)
    .bind(expires_at)
    .execute(&db)
    .await;

    if let Err(e) = result {
        eprintln!("❌ GAGAL MENYIMPAN OTP ULANG untuk {}: {:?}", email, e);
        return response(
            StatusCode::INTERNAL_SERVER_ERROR,
            false,
            "Gagal membuat OTP baru.",
        );
    }

    if let Err(e) = crate::utils::email::send_otp_email(&email, &otp).await {
        eprintln!("❌ GAGAL MENGIRIM ULANG OTP ke {}: {:?}", email, e);

        return response(
            StatusCode::INTERNAL_SERVER_ERROR,
            false,
            "❌ Gagal mengirim email OTP baru. Periksa koneksi internet dan konfigurasi server.",
        );
    }

    response(
        StatusCode::OK,
        true,
        "OTP baru berhasil dikirim.",
    )
}


#[derive(Serialize, Deserialize)]
struct Claims {
    sub: String,
    role: String,
    exp: usize,
}

#[derive(Deserialize)]
pub struct LoginRequest {
    pub email: String,
    pub password: String,
}

#[derive(Serialize)]
pub struct LoginResponse {
    success: bool,
    message: String,
    token: Option<String>,
}

pub async fn login(
    State(db): State<MySqlPool>,
    Json(payload): Json<LoginRequest>,
) -> (StatusCode, Json<LoginResponse>) {

    eprintln!("🔐 Login attempt received for: {}", payload.email);

    let email = payload.email.trim().to_lowercase();

    let user = sqlx::query_as::<_, (
        u64,
        String,
        String,
        Option<chrono::DateTime<chrono::Utc>>,
    )>(
        "SELECT id, password_hash, role, email_verified_at
         FROM users WHERE email = ?"
    )
    .bind(&email)
    .fetch_optional(&db)
    .await;

    eprintln!("🔍 DB query result for '{}': {:?}", email, user);

    let (user_id, password_hash, role, verified_at) = match user {
        Ok(Some(data)) => {
            eprintln!("✅ User found: id={}, verified_at={:?}", data.0, data.3);
            data
        }
        Ok(None) => {
            eprintln!("❌ User NOT found (Ok(None)) for: '{}'", email);
            return (
                StatusCode::UNAUTHORIZED,
                Json(LoginResponse {
                    success: false,
                    message: "Email atau password salah.".into(),
                    token: None,
                }),
            );
        }
        Err(e) => {
            eprintln!("❌ DB query error for '{}': {:?}", email, e);
            return (
                StatusCode::UNAUTHORIZED,
                Json(LoginResponse {
                    success: false,
                    message: "Email atau password salah.".into(),
                    token: None,
                }),
            );
        }
    };

    if verified_at.is_none() {
        return (
            StatusCode::FORBIDDEN,
            Json(LoginResponse {
                success: false,
                message: "⚠️ Akun Anda belum diverifikasi. Silakan daftar ulang (atau masukkan email yang sama) untuk menerima OTP baru.".into(),
                token: None,
            }),
        );
    }

    let parsed_hash = match PasswordHash::new(&password_hash) {
        Ok(hash) => hash,
        Err(e) => {
            eprintln!("❌ PasswordHash parse error: {:?}", e);
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(LoginResponse {
                    success: false,
                    message: "Data password tidak valid.".into(),
                    token: None,
                }),
            );
        }
    };

    if Argon2::default()
        .verify_password(payload.password.as_bytes(), &parsed_hash)
        .is_err()
    {
        eprintln!("❌ Password verification FAILED for email: {}", email);
        return (
            StatusCode::UNAUTHORIZED,
            Json(LoginResponse {
                success: false,
                message: "Email atau password salah.".into(),
                token: None,
            }),
        );
    }

    eprintln!("✅ Password verification SUCCESS for email: {}", email);

    let secret = match std::env::var("JWT_SECRET") {
        Ok(secret) if secret.len() >= 32 => secret,
        _ => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(LoginResponse {
                    success: false,
                    message: "Konfigurasi JWT_SECRET belum benar.".into(),
                    token: None,
                }),
            );
        }
    };

    let claims = Claims {
        sub: user_id.to_string(),
        role: role.clone(),
        exp: (Utc::now().timestamp() + 86400) as usize,
    };

    let token = match encode(
        &Header::default(),
        &claims,
        &EncodingKey::from_secret(secret.as_bytes()),
    ) {
        Ok(token) => token,
        Err(_) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(LoginResponse {
                    success: false,
                    message: "Gagal membuat token login.".into(),
                    token: None,
                }),
            );
        }
    };

    (
        StatusCode::OK,
        Json(LoginResponse {
            success: true,
            message: "Login berhasil.".into(),
            token: Some(token),
        }),
    )
}
