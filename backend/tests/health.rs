mod common;

use axum::http::StatusCode;
use serde_json::json;

#[tokio::test]
async fn health_reports_ok_when_db_reachable() {
    let pool = common::migrated_db().await;
    let (status, body) = common::get_json(pool, "/api/health").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body, json!({ "status": "ok", "db": "connected" }));
}

#[tokio::test]
async fn unknown_route_returns_json_404() {
    let pool = common::migrated_db().await;
    let (status, body) = common::get_json(pool, "/api/does-not-exist").await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(body["error"]["code"], "not_found");
}
