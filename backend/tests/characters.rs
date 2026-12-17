mod common;

use axum::http::StatusCode;
use sqlx::PgPool;

async fn seed(pool: &PgPool) {
    sqlx::query(
        "INSERT INTO characters (name, slug, role, sort_order, is_published) VALUES
            ('Zed', 'zed', 'Friend', 2, true),
            ('Amy', 'amy', 'Hero', 1, true),
            ('Hidden', 'hidden', NULL, 0, false)",
    )
    .execute(pool)
    .await
    .unwrap();
}

#[tokio::test]
async fn list_returns_only_published_sorted() {
    let pool = common::migrated_db().await;
    seed(&pool).await;
    let (status, body) = common::get_json(pool, "/api/characters").await;

    assert_eq!(status, StatusCode::OK);
    let slugs: Vec<&str> = body["data"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| c["slug"].as_str().unwrap())
        .collect();
    assert_eq!(slugs, vec!["amy", "zed"]);
}

#[tokio::test]
async fn show_returns_character_by_slug() {
    let pool = common::migrated_db().await;
    seed(&pool).await;
    let (status, body) = common::get_json(pool, "/api/characters/amy").await;

    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["data"]["name"], "Amy");
    assert_eq!(body["data"]["role"], "Hero");
}

#[tokio::test]
async fn show_hides_unpublished_and_missing() {
    let pool = common::migrated_db().await;
    seed(&pool).await;
    let (hidden, _) = common::get_json(pool.clone(), "/api/characters/hidden").await;
    let (missing, body) = common::get_json(pool, "/api/characters/nope").await;

    assert_eq!(hidden, StatusCode::NOT_FOUND);
    assert_eq!(missing, StatusCode::NOT_FOUND);
    assert_eq!(body["error"]["code"], "not_found");
}
