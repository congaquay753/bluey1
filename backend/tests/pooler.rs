//! Hồi quy: query phải dùng unnamed statement để chạy được sau Supabase Transaction Pooler.
//! pgbouncer (transaction mode, pool size 1) ép nhiều kết nối client dùng chung 1 kết nối server;
//! prepared statement có tên (`sqlx_s_1`) sẽ đụng nhau -> lỗi 42P05.
mod common;

use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use bluey1_api::{build_app, db::lazy_pool, state::AppState};
use tower::ServiceExt;

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn all_requests_succeed_through_transaction_pooler() {
    let direct = common::migrated_db().await;
    sqlx::query(
        "INSERT INTO characters (name, slug, role, sort_order, is_published)
         VALUES ('Amy', 'amy', 'Hero', 1, true)",
    )
    .execute(&direct)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO episodes (slug, title, season, episode_number, video_url, is_published)
         VALUES ('ep', 'Ep', 1, 1, 'https://youtu.be/79kAGBWc18w', true)",
    )
    .execute(&direct)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO activities (slug, title, category, is_published)
         VALUES ('act', 'Act', 'Crafts', true)",
    )
    .execute(&direct)
    .await
    .unwrap();

    let pooled = lazy_pool(&common::pooler_url_for(&direct)).unwrap();
    let app = build_app(AppState { pool: pooled }, &[]);

    let uris = [
        "/api/health",
        "/api/characters",
        "/api/characters/amy",
        "/api/episodes",
        "/api/episodes?season=1",
        "/api/episodes/seasons",
        "/api/episodes/ep",
        "/api/activities",
        "/api/activities?category=crafts",
        "/api/activities/categories",
        "/api/activities/act",
    ];
    let handles: Vec<_> = (0..30)
        .map(|i| {
            let app = app.clone();
            let uri = uris[i % uris.len()];
            tokio::spawn(async move {
                let res = app
                    .oneshot(Request::builder().uri(uri).body(Body::empty()).unwrap())
                    .await
                    .unwrap();
                (uri, res.status())
            })
        })
        .collect();

    let mut failures = Vec::new();
    for h in handles {
        let (uri, status) = h.await.unwrap();
        if status != StatusCode::OK {
            failures.push(format!("{uri} -> {status}"));
        }
    }
    assert!(failures.is_empty(), "non-200 responses: {failures:?}");
}
