//! Thư viện activity: tranh tô màu, đồ thủ công, trò chơi để tải về (làm theo khuôn episodes).
mod model;
mod repo;

pub use model::Activity;

use axum::{
    Router,
    extract::{Path, Query, State},
    response::IntoResponse,
    routing::get,
};
use serde::Deserialize;

use crate::{error::AppError, response::ok, state::AppState};

pub fn routes() -> Router<AppState> {
    // `/activities/categories` là đường dẫn cố định, axum ưu tiên nó hơn `/activities/{slug}`.
    Router::new()
        .route("/activities", get(list))
        .route("/activities/categories", get(categories))
        .route("/activities/{slug}", get(show))
}

/// `category` đọc dạng chuỗi rồi tự kiểm tra, để lỗi trả về theo vỏ JSON của dự án.
#[derive(Debug, Deserialize)]
struct ListQuery {
    category: Option<String>,
}

async fn list(
    State(state): State<AppState>,
    Query(query): Query<ListQuery>,
) -> Result<impl IntoResponse, AppError> {
    let category = query.category.as_deref().map(parse_category).transpose()?;
    let items = repo::list_published(&state.pool, category).await?;
    Ok(ok(items))
}

async fn categories(State(state): State<AppState>) -> Result<impl IntoResponse, AppError> {
    let items = repo::list_categories(&state.pool).await?;
    Ok(ok(items))
}

async fn show(
    State(state): State<AppState>,
    Path(slug): Path<String>,
) -> Result<impl IntoResponse, AppError> {
    let item = repo::find_published_by_slug(&state.pool, &slug)
        .await?
        .ok_or(AppError::NotFound)?;
    Ok(ok(item))
}

fn parse_category(raw: &str) -> Result<&str, AppError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(AppError::BadRequest(
            "category must not be empty".to_string(),
        ));
    }
    Ok(trimmed)
}
