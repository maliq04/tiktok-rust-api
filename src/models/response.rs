
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Deserialize)]
pub struct DownloadRequest {
    pub url: String,
}

#[derive(Serialize)]
pub struct DownloadData {
    pub platform: String,
    pub source: String,
    pub title: Option<String>,
    pub video_url: Option<String>,
    pub thumbnail: Option<String>,
    pub no_watermark_url: Option<String>,
    pub watermark_url: Option<String>,
    pub downloads: HashMap<String, String>,
}

#[derive(Serialize)]
pub struct ApiResponse<T> {
    pub success: bool,
    pub message: String,
    pub data: Option<T>,
}

#[derive(Serialize)]
pub struct ErrorResponse {
    pub success: bool,
    pub message: String,
}
