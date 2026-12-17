//! Tiện ích dùng chung cho test tích hợp.
//!
//! Test KHÔNG BAO GIỜ dùng DATABASE_URL (đó là Supabase). Chỉ dùng TEST_DATABASE_URL,
//! mặc định là Postgres trong Docker: `docker compose -f docker-compose.test.yml up -d`.
#![allow(dead_code)] // mỗi file test chỉ dùng một phần helper

use sqlx::{Connection, PgConnection, PgPool};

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
