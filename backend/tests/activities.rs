mod common;

use axum::http::StatusCode;
use serde_json::{Value, json};
use sqlx::PgPool;

async fn seed(pool: &PgPool) {
    sqlx::query(
        "INSERT INTO activities (slug, title, category, description, file_url, preview_url, sort_order, is_published) VALUES
            ('paper-boat', 'Paper Boat', 'Crafts', 'Fold a boat.', 'https://cdn.example.com/boat.pdf', '/images/activities/boat.png', 2, true),
            ('apple-mask', 'Apple Mask', ' crafts ', NULL, NULL, NULL, 2, true),
            ('colour-me', 'Colour Me', 'Colouring', NULL, NULL, NULL, 1, true),
            ('blank-cat', 'Blank Cat', '  ', NULL, NULL, NULL, 3, true),
            ('mystery', 'Mystery', NULL, NULL, NULL, NULL, 3, true),
            ('hidden-game', 'Hidden Game', 'Games', NULL, NULL, NULL, 0, false)",
    )
    .execute(pool)
    .await
    .unwrap();
}

fn slugs(body: &Value) -> Vec<&str> {
    body["data"]
        .as_array()
        .unwrap()
        .iter()
        .map(|a| a["slug"].as_str().unwrap())
        .collect()
}

#[tokio::test]
async fn list_returns_published_in_sort_order_then_title() {
    let pool = common::migrated_db().await;
    seed(&pool).await;
    let (status, body) = common::get_json(pool, "/api/activities").await;

    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        slugs(&body),
        vec![
            "colour-me",
            "apple-mask",
            "paper-boat",
            "blank-cat",
            "mystery"
        ]
    );
}

#[tokio::test]
async fn list_filters_by_category_ignoring_case_and_spaces() {
    let pool = common::migrated_db().await;
    seed(&pool).await;
    for uri in [
        "/api/activities?category=crafts",
        "/api/activities?category=CRAFTS",
        "/api/activities?category=%20Crafts%20",
    ] {
        let (status, body) = common::get_json(pool.clone(), uri).await;
        assert_eq!(status, StatusCode::OK, "uri: {uri}");
        assert_eq!(slugs(&body), vec!["apple-mask", "paper-boat"], "uri: {uri}");
    }
}

#[tokio::test]
async fn list_returns_empty_for_unknown_or_unpublished_category() {
    let pool = common::migrated_db().await;
    seed(&pool).await;
    let (s1, games) = common::get_json(pool.clone(), "/api/activities?category=Games").await;
    let (s2, nope) = common::get_json(pool, "/api/activities?category=Nope").await;

    assert_eq!(s1, StatusCode::OK);
    assert!(slugs(&games).is_empty());
    assert_eq!(s2, StatusCode::OK);
    assert!(slugs(&nope).is_empty());
}

#[tokio::test]
async fn list_rejects_blank_category() {
    let pool = common::migrated_db().await;
    for uri in [
        "/api/activities?category=",
        "/api/activities?category=%20%20",
    ] {
        let (status, body) = common::get_json(pool.clone(), uri).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "uri: {uri}");
        assert_eq!(body["error"]["code"], "bad_request", "uri: {uri}");
        assert_eq!(
            body["error"]["message"], "category must not be empty",
            "uri: {uri}"
        );
    }
}

#[tokio::test]
async fn categories_are_merged_trimmed_and_sorted() {
    let pool = common::migrated_db().await;
    seed(&pool).await;
    let (status, body) = common::get_json(pool, "/api/activities/categories").await;

    assert_eq!(status, StatusCode::OK);
    // "Crafts" và " crafts " gộp làm một (chữ hoa thắng theo COLLATE "C");
    // bỏ NULL, chuỗi trắng và "Games" (chỉ có activity chưa publish).
    assert_eq!(body["data"], json!(["Colouring", "Crafts"]));
}

#[tokio::test]
async fn show_returns_activity_by_slug() {
    let pool = common::migrated_db().await;
    seed(&pool).await;
    let (status, body) = common::get_json(pool, "/api/activities/paper-boat").await;

    assert_eq!(status, StatusCode::OK);
    let a = &body["data"];
    assert_eq!(a["title"], "Paper Boat");
    assert_eq!(a["category"], "Crafts");
    assert_eq!(a["description"], "Fold a boat.");
    assert_eq!(a["file_url"], "https://cdn.example.com/boat.pdf");
    assert_eq!(a["preview_url"], "/images/activities/boat.png");
    assert_eq!(a["sort_order"], 2);
}

#[tokio::test]
async fn show_hides_unpublished_and_missing() {
    let pool = common::migrated_db().await;
    seed(&pool).await;
    let (hidden, _) = common::get_json(pool.clone(), "/api/activities/hidden-game").await;
    let (missing, body) = common::get_json(pool, "/api/activities/nope").await;

    assert_eq!(hidden, StatusCode::NOT_FOUND);
    assert_eq!(missing, StatusCode::NOT_FOUND);
    assert_eq!(body["error"]["code"], "not_found");
}
