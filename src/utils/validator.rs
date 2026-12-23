
use url::Url;

pub fn validate_tiktok_url(input: &str) -> Result<String, String> {
    let input = input.trim();

    if input.is_empty() {
        return Err("URL tidak boleh kosong".into());
    }

    if input.len() > 2048 {
        return Err("URL terlalu panjang".into());
    }

    let parsed = Url::parse(input)
        .map_err(|_| "Format URL tidak valid")?;

    if parsed.scheme() != "https" {
        return Err("URL harus menggunakan HTTPS".into());
    }

    let host = parsed.host_str()
        .ok_or("Hostname tidak ditemukan")?
        .to_ascii_lowercase();

    let valid_host = host == "tiktok.com"
        || host.ends_with(".tiktok.com");

    if !valid_host {
        return Err("Hanya URL TikTok yang diperbolehkan".into());
    }

    if !parsed.path().contains("/video/")
        && host == "www.tiktok.com"
    {
        return Err("URL harus mengarah ke halaman video TikTok".into());
    }

    Ok(parsed.to_string())
}
