use lettre::{
    message::header::ContentType,
    transport::smtp::authentication::Credentials,
    AsyncSmtpTransport,
    AsyncTransport,
    Message,
    Tokio1Executor,
};

pub async fn send_otp_email(
    recipient: &str,
    otp: &str,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {

    let username = std::env::var("SMTP_USERNAME")?;
    let password = std::env::var("SMTP_PASSWORD")?;
    let sender = std::env::var("SMTP_FROM")?;

    let email = Message::builder()
        .from(sender.parse()?)
        .to(recipient.parse()?)
        .subject("Verifikasi Email - TikTok Rust API")
        .header(ContentType::TEXT_HTML)
        .body(format!(
            "<h2>Verifikasi Email</h2>
             <p>Kode OTP kamu:</p>
             <h1>{}</h1>
             <p>Kode berlaku selama 5 menit.</p>",
            otp
        ))?;

    let credentials = Credentials::new(username, password);

    let mailer = AsyncSmtpTransport::<Tokio1Executor>::relay(
        "smtp.gmail.com"
    )?
    .credentials(credentials)
    .build();

    mailer.send(email).await?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_env_smtp_vars_load() {
        dotenvy::dotenv().ok();
        assert!(std::env::var("SMTP_USERNAME").is_ok(), "SMTP_USERNAME missing");
        assert!(std::env::var("SMTP_PASSWORD").is_ok(), "SMTP_PASSWORD missing");
        assert!(std::env::var("SMTP_FROM").is_ok(), "SMTP_FROM missing");
        assert!(std::env::var("JWT_SECRET").is_ok(), "JWT_SECRET missing");
    }

    #[tokio::test]
    #[ignore = "requires live Gmail SMTP network access"]
    async fn test_smtp_connection() {
        dotenvy::dotenv().ok();

        let username = std::env::var("SMTP_USERNAME").expect("SMTP_USERNAME missing");
        let password = std::env::var("SMTP_PASSWORD").expect("SMTP_PASSWORD missing");
        let sender = std::env::var("SMTP_FROM").expect("SMTP_FROM missing");

        let _email = Message::builder()
            .from(sender.parse().expect("invalid sender"))
            .to("maliqalfathir04@gmail.com".parse().expect("invalid recipient"))
            .subject("Verifikasi Email - TikTok Rust API")
            .header(ContentType::TEXT_HTML)
            .body("test".to_string())
            .expect("failed to build message");

        let credentials = Credentials::new(username, password);

        let mailer: AsyncSmtpTransport<Tokio1Executor> =
            AsyncSmtpTransport::<Tokio1Executor>::relay("smtp.gmail.com")
            .expect("relay failed")
            .credentials(credentials)
            .build();

        let ok = mailer.test_connection().await.expect("test_connection failed");
        assert!(ok);
    }
}