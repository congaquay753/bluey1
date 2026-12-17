use axum::{
    extract::{Path, State},
    http::{HeaderValue, Method, StatusCode},
    routing::{delete, get, post},
    Json, Router,
};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sqlx::{PgPool, Row};
use std::env;
use tower_http::cors::{AllowOrigin, Any, CorsLayer};
use uuid::Uuid;

#[derive(Serialize)]
struct HealthResponse {
    status: &'static str,
    db: &'static str,
}

#[derive(Deserialize)]
struct FavoritePayload {
    user_key: String,
    item_type: String,
    item_id: Uuid,
}

#[derive(Deserialize)]
struct FeedbackPayload {
    sender_name: String,
    email: Option<String>,
    message: String,
}

async fn root() -> &'static str {
    "bluey1-api is running"
}

async fn health(State(pool): State<PgPool>) -> Result<Json<HealthResponse>, (StatusCode, String)> {
    sqlx::query_scalar::<_, i32>("SELECT 1")
        .fetch_one(&pool)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, format!("DB error: {e}")))?;

    Ok(Json(HealthResponse {
        status: "ok",
        db: "connected",
    }))
}

async fn fetch_all_rows(pool: &PgPool, table: &str) -> Result<Json<Vec<Value>>, (StatusCode, String)> {
    let sql = format!("SELECT row_to_json(t) AS data FROM {table} t ORDER BY created_at DESC");
    let rows = sqlx::query(&sql)
        .fetch_all(pool)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, format!("Query {table} error: {e}")))?;

    let items: Vec<Value> = rows
        .into_iter()
        .filter_map(|r| r.try_get::<Value, _>("data").ok())
        .collect();

    Ok(Json(items))
}

async fn list_characters(State(pool): State<PgPool>) -> Result<Json<Vec<Value>>, (StatusCode, String)> {
    fetch_all_rows(&pool, "characters").await
}

async fn list_episodes(State(pool): State<PgPool>) -> Result<Json<Vec<Value>>, (StatusCode, String)> {
    fetch_all_rows(&pool, "episodes").await
}

async fn list_activities(State(pool): State<PgPool>) -> Result<Json<Vec<Value>>, (StatusCode, String)> {
    fetch_all_rows(&pool, "activities").await
}

async fn list_favorites(State(pool): State<PgPool>) -> Result<Json<Vec<Value>>, (StatusCode, String)> {
    fetch_all_rows(&pool, "favorites").await
}

async fn create_favorite(
    State(pool): State<PgPool>,
    Json(payload): Json<FavoritePayload>,
) -> Result<(StatusCode, Json<Value>), (StatusCode, String)> {
    if payload.user_key.trim().is_empty() || payload.item_type.trim().is_empty() {
        return Err((
            StatusCode::BAD_REQUEST,
            "user_key and item_type must not be empty".to_string(),
        ));
    }

    let row = sqlx::query(
        "INSERT INTO favorites (user_key, item_type, item_id)
         VALUES ($1, $2, $3)
         RETURNING row_to_json(favorites) AS data",
    )
    .bind(payload.user_key.trim())
    .bind(payload.item_type.trim())
    .bind(payload.item_id)
    .fetch_one(&pool)
    .await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, format!("Insert favorite error: {e}")))?;

    let created: Value = row.try_get("data").unwrap_or_else(|_| json!({}));
    Ok((StatusCode::CREATED, Json(created)))
}

async fn delete_favorite(
    State(pool): State<PgPool>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, (StatusCode, String)> {
    let res = sqlx::query("DELETE FROM favorites WHERE id = $1")
        .bind(id)
        .execute(&pool)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, format!("Delete favorite error: {e}")))?;

    if res.rows_affected() == 0 {
        return Err((StatusCode::NOT_FOUND, "Favorite not found".to_string()));
    }

    Ok(StatusCode::NO_CONTENT)
}

async fn create_feedback(
    State(pool): State<PgPool>,
    Json(payload): Json<FeedbackPayload>,
) -> Result<(StatusCode, Json<Value>), (StatusCode, String)> {
    if payload.sender_name.trim().is_empty() || payload.message.trim().is_empty() {
        return Err((
            StatusCode::BAD_REQUEST,
            "sender_name and message must not be empty".to_string(),
        ));
    }

    let row = sqlx::query(
        "INSERT INTO feedbacks (sender_name, email, message)
         VALUES ($1, $2, $3)
         RETURNING row_to_json(feedbacks) AS data",
    )
    .bind(payload.sender_name.trim())
    .bind(payload.email)
    .bind(payload.message.trim())
    .fetch_one(&pool)
    .await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, format!("Insert feedback error: {e}")))?;

    let created: Value = row.try_get("data").unwrap_or_else(|_| json!({}));
    Ok((StatusCode::CREATED, Json(created)))
}

pub fn build_cors() -> CorsLayer {
    let origins_raw = env::var("ALLOWED_ORIGINS").unwrap_or_default();
    let origins: Vec<HeaderValue> = origins_raw
        .split(',')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .filter_map(|s| HeaderValue::from_str(s).ok())
        .collect();

    let cors = CorsLayer::new()
        .allow_methods([Method::GET, Method::POST, Method::DELETE, Method::OPTIONS])
        .allow_headers(Any);

    if origins.is_empty() {
        cors.allow_origin(Any)
    } else {
        cors.allow_origin(AllowOrigin::list(origins))
    }
}

pub fn create_router(pool: PgPool) -> Router {
    Router::new()
        .route("/", get(root))
        .route("/health", get(health))
        .route("/characters", get(list_characters))
        .route("/episodes", get(list_episodes))
        .route("/activities", get(list_activities))
        .route("/favorites", get(list_favorites).post(create_favorite))
        .route("/favorites/{id}", delete(delete_favorite))
        .route("/feedbacks", post(create_feedback))
        .with_state(pool)
        .layer(build_cors())
}
