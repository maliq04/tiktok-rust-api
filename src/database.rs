
use sqlx::{
    mysql::MySqlPoolOptions,
    MySqlPool,
};

pub async fn connect() -> MySqlPool {
    let database_url = std::env::var("DATABASE_URL")
        .expect("DATABASE_URL tidak ditemukan di file .env");

    let pool = MySqlPoolOptions::new()
        .max_connections(10)
        .connect(&database_url)
        .await
        .expect("Gagal terhubung ke MySQL");

    println!("MySQL berhasil terhubung!");

    pool
}
