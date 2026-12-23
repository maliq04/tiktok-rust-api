
use axum::{
    extract::Query,
    http::{
        header::{CONTENT_DISPOSITION, CONTENT_TYPE},
        HeaderMap,
        StatusCode,
    },
    response::IntoResponse,
    Json,
};

use serde::Deserialize;

#[derive(Deserialize)]
pub struct DownloadQuery {
    pub url: String,
}

// ==========================================
// HEALTH CHECK
// ==========================================

pub async fn health_check() -> impl IntoResponse {
    Json(serde_json::json!({
        "success": true,
        "message": "TikTok Downloader API is running",
        "version": "0.1.0"
    }))
}

// ==========================================
// DOWNLOAD VIDEO
// ==========================================

pub async fn download_video(
    Query(query): Query<DownloadQuery>,
) -> impl IntoResponse {

    // 1. Validasi URL TikTok
    if let Err(err) =
        crate::utils::validator::validate_tiktok_url(&query.url)
    {
        eprintln!("URL TikTok tidak valid: {:?}", err);

        return (
            StatusCode::BAD_REQUEST,
            "URL TikTok tidak valid",
        )
            .into_response();
    }

    // 2. Jalankan library downloader
    let result = tokio::task::spawn_blocking(move || {
        rahad_all_downloader::download(&query.url)
    })
    .await;

    let result = match result {
        Ok(Ok(data)) => data,

        Ok(Err(err)) => {
            eprintln!("Downloader error: {:?}", err);

            return (
                StatusCode::BAD_GATEWAY,
                "Library downloader gagal memproses video",
            )
                .into_response();
        }

        Err(err) => {
            eprintln!("Downloader task error: {}", err);

            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                "Proses downloader mengalami kesalahan",
            )
                .into_response();
        }
    };

    // 3. Ambil URL video
    let video_url = match result.video_url {
        Some(url) if !url.trim().is_empty() => url,

        _ => {
            eprintln!("URL video tidak ditemukan");

            return (
                StatusCode::NOT_FOUND,
                "URL video tidak tersedia",
            )
                .into_response();
        }
    };

    // 4. Buat HTTP Client
    let client = match reqwest::Client::builder()
        .user_agent(
            "Mozilla/5.0 (Windows NT 10.0; Win64; x64) \
             AppleWebKit/537.36 (KHTML, like Gecko) \
             Chrome/126.0.0.0 Safari/537.36"
        )
        .timeout(std::time::Duration::from_secs(60))
        .build()
    {
        Ok(client) => client,

        Err(err) => {
            eprintln!("Gagal membuat HTTP client: {}", err);

            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                "Gagal membuat HTTP client",
            )
                .into_response();
        }
    };

    // 5. Request video ke CDN
    let response = match client
        .get(&video_url)
        .header(reqwest::header::ACCEPT, "*/*")
        .header(
            reqwest::header::REFERER,
            "https://www.tiktok.com/",
        )
        .send()
        .await
    {
        Ok(response) if response.status().is_success() => response,

        Ok(response) => {
            eprintln!(
                "CDN mengembalikan status: {}",
                response.status()
            );

            return (
                StatusCode::BAD_GATEWAY,
                "Server sumber gagal menyediakan video",
            )
                .into_response();
        }

        Err(err) => {
            eprintln!("Gagal mengakses URL video: {}", err);

            return (
                StatusCode::BAD_GATEWAY,
                "Gagal mengakses server video",
            )
                .into_response();
        }
    };

    // 6. Debug informasi CDN
    eprintln!("========== CDN DEBUG ==========");

    eprintln!(
        "CDN STATUS: {}",
        response.status()
    );

    eprintln!(
        "CDN CONTENT LENGTH: {:?}",
        response.content_length()
    );

    eprintln!(
        "CDN CONTENT TYPE: {:?}",
        response.headers().get(CONTENT_TYPE)
    );

    eprintln!(
        "CDN HOST: {:?}",
        response.url().host_str()
    );

    eprintln!("===============================");

    // 7. Periksa Content-Type
    let content_type = response
        .headers()
        .get(CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .unwrap_or("unknown")
        .to_lowercase();

    // 8. Baca file video
    let bytes = match response.bytes().await {
        Ok(bytes) => bytes,

        Err(err) => {
            eprintln!("Gagal membaca video: {}", err);

            return (
                StatusCode::BAD_GATEWAY,
                "Gagal membaca file video",
            )
                .into_response();
        }
    };

    // 9. Periksa apakah file kosong
    if bytes.is_empty() {
        eprintln!("File video kosong dari server sumber");

        return (
            StatusCode::BAD_GATEWAY,
            "File video kosong dari server sumber",
        )
            .into_response();
    }

    // 10. Tolak respons HTML atau JSON
    if content_type.contains("text/html")
        || content_type.contains("application/json")
    {
        eprintln!(
            "Respons bukan video. Content-Type: {}",
            content_type
        );

        return (
            StatusCode::BAD_GATEWAY,
            "Server sumber tidak mengembalikan file video",
        )
            .into_response();
    }

    // 11. Tampilkan ukuran file
    eprintln!(
        "VIDEO BERHASIL DIAMBIL: {} bytes",
        bytes.len()
    );

    // 12. Siapkan header download
    let mut headers = HeaderMap::new();

    headers.insert(
        CONTENT_TYPE,
        "video/mp4".parse().unwrap(),
    );

    headers.insert(
        CONTENT_DISPOSITION,
        "attachment; filename=\"tiktok-video.mp4\""
            .parse()
            .unwrap(),
    );

    // 13. Kirim file video ke pengguna
    (
        StatusCode::OK,
        headers,
        bytes,
    )
        .into_response()
}
