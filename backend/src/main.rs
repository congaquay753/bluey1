//! Entry chạy trên máy: `cargo run --bin server` (cổng PORT, mặc định 8080).
use std::{env, net::SocketAddr};

use bluey1_api::{build_app, config::Config, db, state::AppState};
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()))
        .init();

    let config =
        Config::from_env().unwrap_or_else(|e| panic!("Config error: {e}. Check backend/.env"));
    let pool =
        db::lazy_pool(&config.database_url).expect("DATABASE_URL is not a valid Postgres URL");

    // Thử kết nối ngay để báo lỗi sớm khi chạy local.
    sqlx::query("SELECT 1")
        .execute(&pool)
        .await
        .expect("Cannot reach the database. Check DATABASE_URL in backend/.env");

    let app = build_app(AppState { pool }, &config.allowed_origins);

    let port: u16 = env::var("PORT")
        .ok()
        .and_then(|p| p.parse().ok())
        .unwrap_or(8080);
    let addr = SocketAddr::from(([127, 0, 0, 1], port));
    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .expect("Cannot bind port");
    tracing::info!("API listening on http://{addr}");
    axum::serve(listener, app).await.expect("Server error");
}
