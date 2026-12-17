use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use bluey1_api::unavailable_app;
use http_body_util::BodyExt;
use serde_json::{Value, json};
use tower::ServiceExt;

#[tokio::test]
async fn unavailable_app_returns_503_json_for_any_path() {
    let app = unavailable_app("missing environment variable DATABASE_URL".into());
    let response = app
        .oneshot(
            Request::builder()
                .uri("/api/health")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::SERVICE_UNAVAILABLE);
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    let body: Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(
        body,
        json!({ "status": "error", "reason": "missing environment variable DATABASE_URL" })
    );
}
