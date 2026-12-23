use axum::{
    routing::{delete, get, get_service, patch, post},
    Router,
};

use sqlx::MySqlPool;
use tower_http::services::{ServeDir, ServeFile};

use crate::handlers::download::{download_video, health_check};

use crate::handlers::auth::{login, register, resend_otp, verify_email};

use crate::handlers::user::get_overview;

use crate::handlers::api_keys::{
    create_api_key, delete_api_key, list_api_keys, update_api_key,
};

use crate::handlers::request_history::get_request_history;

use crate::handlers::profile::{change_password, update_username};


pub fn create_router() -> Router<MySqlPool> {
    Router::new()
        .route("/", get_service(ServeFile::new("public/index.html")))
        .route("/api/health", get(health_check))
        .route("/api/download", get(download_video))
        // Authentication
        .route("/api/auth/register", post(register))
        .route("/api/auth/verify-email", post(verify_email))
        .route("/api/auth/resend-otp", post(resend_otp))
        .route("/api/auth/login", post(login))
        // User Dashboard — Overview
        .route("/api/user/overview", get(get_overview))
        // User Dashboard — API Keys
        .route("/api/user/api-keys", get(list_api_keys))
        .route("/api/user/api-keys", post(create_api_key))
        .route("/api/user/api-keys/{id}", patch(update_api_key))
        .route("/api/user/api-keys/{id}", delete(delete_api_key))
        // User Dashboard — Request History
        .route("/api/user/request-history", get(get_request_history))
        // User Dashboard — Profile & Security
        .route("/api/user/profile/username", patch(update_username))
        .route("/api/user/security/change-password", post(change_password))
        // Frontend
        .fallback_service(ServeDir::new("public"))
}
