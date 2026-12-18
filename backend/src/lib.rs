pub mod config;
pub mod db;
pub mod error;
pub mod features;
pub mod response;
pub mod state;

use axum::http::{HeaderValue, Method, header};
use axum::{Json, Router, http::StatusCode, response::IntoResponse};
use serde_json::json;
use tower_http::cors::{AllowOrigin, CorsLayer};

use crate::error::AppError;
use crate::state::AppState;

/// Router đầy đủ của API. main.rs (local) và api/index.rs (Vercel) cùng gọi hàm này.
pub fn build_app(state: AppState, allowed_origins: &[String]) -> Router {
    let api = Router::new()
        .merge(features::health::routes())
        .merge(features::characters::routes())
        .merge(features::episodes::routes())
        .merge(features::activities::routes());

    Router::new()
        .nest("/api", api)
        .fallback(not_found)
        .layer(build_cors(allowed_origins))
        .with_state(state)
}

/// Router dự phòng khi không đọc được cấu hình: mọi request trả 503 JSON.
pub fn unavailable_app(reason: String) -> Router {
    Router::new().fallback(move || {
        let reason = reason.clone();
        async move {
            (
                StatusCode::SERVICE_UNAVAILABLE,
                Json(json!({ "status": "error", "reason": reason })),
            )
        }
    })
}

async fn not_found() -> impl IntoResponse {
    AppError::NotFound
}

/// CORS chặt: chỉ cho phép đúng các origin trong danh sách. Danh sách rỗng = không cho origin nào.
pub fn build_cors(allowed_origins: &[String]) -> CorsLayer {
    let origins: Vec<HeaderValue> = allowed_origins
        .iter()
        .filter_map(|o| HeaderValue::from_str(o).ok())
        .collect();

    CorsLayer::new()
        .allow_origin(AllowOrigin::list(origins))
        .allow_methods([Method::GET, Method::POST, Method::DELETE])
        .allow_headers([header::CONTENT_TYPE])
}
