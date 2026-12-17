//! Entry cho Vercel (runtime Rust chính thức). vercel.json rewrite mọi path về /api/index.
use bluey1_api::{build_app, config::Config, db, state::AppState, unavailable_app};
use tower::ServiceBuilder;
use tracing_subscriber::EnvFilter;
use vercel_runtime::Error;
use vercel_runtime::axum::VercelLayer;

#[tokio::main]
async fn main() -> Result<(), Error> {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()))
        .init();

    let router = match Config::from_env() {
        Ok(config) => match db::lazy_pool(&config.database_url) {
            Ok(pool) => build_app(AppState { pool }, &config.allowed_origins),
            Err(e) => unavailable_app(format!("invalid DATABASE_URL: {e}")),
        },
        Err(e) => unavailable_app(e.to_string()),
    };

    let app = ServiceBuilder::new()
        .layer(VercelLayer::new())
        .service(router);
    vercel_runtime::run(app).await
}
