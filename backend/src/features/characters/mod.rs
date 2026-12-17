//! Tính năng mẫu. Thêm tính năng mới: chép thư mục này, đổi model + SQL,
//! rồi thêm `.merge(features::<ten>::routes())` trong lib.rs.
mod model;
mod repo;

pub use model::Character;

use axum::{
    Router,
    extract::{Path, State},
    response::IntoResponse,
    routing::get,
};

use crate::{error::AppError, response::ok, state::AppState};

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/characters", get(list))
        .route("/characters/{slug}", get(show))
}

async fn list(State(state): State<AppState>) -> Result<impl IntoResponse, AppError> {
    let items = repo::list_published(&state.pool).await?;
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
