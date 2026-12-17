//! Tiện ích dùng chung cho test tích hợp.
//!
//! Test KHÔNG BAO GIỜ dùng DATABASE_URL (đó là Supabase). Chỉ dùng TEST_DATABASE_URL,
//! mặc định là Postgres trong Docker: `docker compose -f docker-compose.test.yml up -d`.
#![allow(dead_code)] // mỗi file test chỉ dùng một phần helper

use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use bluey1_api::{build_app, state::AppState};
use http_body_util::BodyExt;
use serde_json::Value;
use sqlx::{Connection, PgConnection, PgPool};
use tower::ServiceExt;

const DEFAULT_TEST_DATABASE_URL: &str = "postgres://postgres:postgres@localhost:54329/postgres";

fn admin_url() -> String {
    std::env::var("TEST_DATABASE_URL").unwrap_or_else(|_| DEFAULT_TEST_DATABASE_URL.to_string())
}

/// Tạo một database mới tinh (tên ngẫu nhiên), chưa chạy migration.
pub async fn empty_db() -> PgPool {
    let admin_url = admin_url();
    let name = format!("test_{}", uuid::Uuid::new_v4().simple());

    let mut admin = PgConnection::connect(&admin_url).await.unwrap_or_else(|e| {
        panic!("Cannot connect to test Postgres at {admin_url}: {e}. Did you run docker compose -f docker-compose.test.yml up -d?")
    });
    sqlx::query(&format!("CREATE DATABASE {name}"))
        .execute(&mut admin)
        .await
        .unwrap();

    let (base, _) = admin_url.rsplit_once('/').unwrap();
    PgPool::connect(&format!("{base}/{name}")).await.unwrap()
}

/// Database mới đã chạy đủ migration.
pub async fn migrated_db() -> PgPool {
    let pool = empty_db().await;
    sqlx::migrate!("./migrations").run(&pool).await.unwrap();
    pool
}

/// Gửi GET tới router (không cần mở cổng mạng), trả về (status, JSON body).
pub async fn get_json(pool: PgPool, uri: &str) -> (StatusCode, Value) {
    let app = build_app(AppState { pool }, &[]);
    let response = app
        .oneshot(Request::builder().uri(uri).body(Body::empty()).unwrap())
        .await
        .unwrap();
    let status = response.status();
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    let json = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
    (status, json)
}

const DEFAULT_TEST_POOLER_URL_BASE: &str = "postgres://postgres:postgres@localhost:54330";

/// URL tới CÙNG database của `pool`, nhưng đi qua pgbouncer (transaction mode, cổng 54330)
/// giả lập Supabase Transaction Pooler. Chạy: `docker compose -f docker-compose.test.yml up -d`.
pub fn pooler_url_for(pool: &PgPool) -> String {
    let base = std::env::var("TEST_POOLER_URL_BASE")
        .unwrap_or_else(|_| DEFAULT_TEST_POOLER_URL_BASE.to_string());
    let db = pool
        .connect_options()
        .get_database()
        .expect("test pool has a database name")
        .to_string();
    format!("{}/{db}", base.trim_end_matches('/'))
}
