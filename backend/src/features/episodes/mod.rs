//! Thư viện tập phim (làm theo khuôn characters).
mod model;
mod repo;
pub mod youtube;

pub use model::Episode;

use axum::{
    Router,
    extract::{Path, Query, State},
    response::IntoResponse,
    routing::get,
};
use serde::Deserialize;

use crate::{error::AppError, response::ok, state::AppState};

pub fn routes() -> Router<AppState> {
    // `/episodes/seasons` là đường dẫn cố định, axum ưu tiên nó hơn `/episodes/{slug}`.
    Router::new()
        .route("/episodes", get(list))
        .route("/episodes/seasons", get(seasons))
        .route("/episodes/{slug}", get(show))
}

/// `season` đọc dạng chuỗi rồi tự parse, để lỗi trả về theo vỏ JSON của dự án
/// (lỗi parse của axum là text thuần).
#[derive(Debug, Deserialize)]
struct ListQuery {
    season: Option<String>,
}

async fn list(
    State(state): State<AppState>,
    Query(query): Query<ListQuery>,
) -> Result<impl IntoResponse, AppError> {
    let season = query.season.as_deref().map(parse_season).transpose()?;
    let items = repo::list_published(&state.pool, season).await?;
    Ok(ok(items))
}

async fn seasons(State(state): State<AppState>) -> Result<impl IntoResponse, AppError> {
    let items = repo::list_seasons(&state.pool).await?;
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

fn parse_season(raw: &str) -> Result<i32, AppError> {
    raw.parse::<i32>()
        .ok()
        .filter(|n| *n > 0)
        .ok_or_else(|| AppError::BadRequest("season must be a positive integer".to_string()))
}
