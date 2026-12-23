

mod database;
mod handlers;
mod models;
mod routes;
mod utils;

use axum::http::Method;
use tokio::net::TcpListener;
use tower_http::cors::{Any, CorsLayer};
use tower_http::trace::TraceLayer;
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() {
    if let Err(err) = dotenvy::dotenv() {
        eprintln!("⚠️ Peringatan saat memuat .env: {}", err);
    }

    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| EnvFilter::new("info"))
        )
        .init();

    // Koneksi database MySQL
    let db = database::connect().await;

    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods([Method::GET, Method::POST])
        .allow_headers(Any);

    let app = routes::create_router()
    .with_state(db)
    .layer(cors)
    .layer(TraceLayer::new_for_http());

    let listener = TcpListener::bind("0.0.0.0:3000")
        .await
        .expect("Gagal membuka port 3000");

    tracing::info!("API berjalan di http://0.0.0.0:3000");

    axum::serve(listener, app)
        .await
        .expect("Server error");
}
