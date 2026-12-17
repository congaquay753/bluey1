use bluey1_api::create_router;
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};
use std::{env, str::FromStr, sync::OnceLock};
use tower::ServiceExt;
use vercel_runtime::{run, Body, Error, Request, Response};

static POOL: OnceLock<sqlx::PgPool> = OnceLock::new();

async fn get_pool() -> Result<sqlx::PgPool, Error> {
    if let Some(pool) = POOL.get() {
        return Ok(pool.clone());
    }

    let database_url = env::var("DATABASE_URL")
        .map_err(|_| Error::from("DATABASE_URL must be set"))?;

    // Tắt prepared statement cache để tương thích với Supabase Transaction Pooler (cổng 6543)
    let connect_options = PgConnectOptions::from_str(&database_url)
        .map_err(|e| Error::from(format!("Invalid DATABASE_URL: {e}")))?
        .statement_cache_capacity(0);

    let pool = PgPoolOptions::new()
        .max_connections(2)
        .connect_with(connect_options)
        .await
        .map_err(|e| Error::from(format!("DB connection failed: {e}")))?;

    let _ = POOL.set(pool.clone());
    Ok(pool)
}

#[tokio::main]
async fn main() -> Result<(), Error> {
    run(handler).await
}

pub async fn handler(req: Request) -> Result<Response<Body>, Error> {
    let pool = get_pool().await?;
    let app = create_router(pool);
    let resp = app.oneshot(req).await.map_err(|e| Error::from(e.to_string()))?;
    Ok(resp)
}