mod common;

use axum::http::StatusCode;
use serde_json::Value;
use sqlx::PgPool;

const YT: &str = "79kAGBWc18w";

async fn seed(pool: &PgPool) {
    sqlx::query(
        "INSERT INTO episodes (slug, title, season, episode_number, sort_order, video_url, thumbnail_url, is_published) VALUES
            ('s2-e1', 'Second One', 2, 1, 0, NULL, NULL, true),
            ('s1-e2', 'First Two', 1, 2, 0, 'https://youtu.be/79kAGBWc18w', NULL, true),
            ('s1-special', 'First Special', 1, NULL, 0, NULL, NULL, true),
            ('s1-e1', 'First One', 1, 1, 0, 'https://www.youtube.com/watch?v=79kAGBWc18w&list=RD79kAGBWc18w', 'https://cdn.example.com/own.jpg', true),
            ('s1-hidden', 'Hidden One', 1, 3, 0, NULL, NULL, false),
            ('s3-hidden', 'Hidden Three', 3, 1, 0, NULL, NULL, false)",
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
        .map(|e| e["slug"].as_str().unwrap())
        .collect()
}

#[tokio::test]
async fn list_returns_published_in_season_and_episode_order() {
    let pool = common::migrated_db().await;
    seed(&pool).await;
    let (status, body) = common::get_json(pool, "/api/episodes").await;

    assert_eq!(status, StatusCode::OK);
    // episode_number NULL đứng cuối mùa; tập chưa publish bị ẩn.
    assert_eq!(slugs(&body), vec!["s1-e1", "s1-e2", "s1-special", "s2-e1"]);
}

#[tokio::test]
async fn list_filters_by_season() {
    let pool = common::migrated_db().await;
    seed(&pool).await;
    let (s2, body2) = common::get_json(pool.clone(), "/api/episodes?season=2").await;
    let (s3, body3) = common::get_json(pool.clone(), "/api/episodes?season=3").await;
    let (s9, body9) = common::get_json(pool, "/api/episodes?season=9").await;

    assert_eq!(s2, StatusCode::OK);
    assert_eq!(slugs(&body2), vec!["s2-e1"]);
    // Mùa 3 chỉ có tập chưa publish; mùa 9 không có gì: đều là danh sách rỗng.
    assert_eq!(s3, StatusCode::OK);
    assert!(slugs(&body3).is_empty());
    assert_eq!(s9, StatusCode::OK);
    assert!(slugs(&body9).is_empty());
}

#[tokio::test]
async fn list_rejects_invalid_season() {
    let pool = common::migrated_db().await;
    for uri in [
        "/api/episodes?season=abc",
        "/api/episodes?season=0",
        "/api/episodes?season=-1",
        "/api/episodes?season=",
        "/api/episodes?season=99999999999",
    ] {
        let (status, body) = common::get_json(pool.clone(), uri).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "uri: {uri}");
        assert_eq!(body["error"]["code"], "bad_request", "uri: {uri}");
        assert_eq!(
            body["error"]["message"], "season must be a positive integer",
            "uri: {uri}"
        );
    }
}

#[tokio::test]
async fn seasons_lists_only_seasons_with_published_episodes() {
    let pool = common::migrated_db().await;
    seed(&pool).await;
    let (status, body) = common::get_json(pool, "/api/episodes/seasons").await;

    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["data"], serde_json::json!([1, 2]));
}

#[tokio::test]
async fn show_returns_episode_with_youtube_fields() {
    let pool = common::migrated_db().await;
    seed(&pool).await;
    let (status, body) = common::get_json(pool, "/api/episodes/s1-e1").await;

    assert_eq!(status, StatusCode::OK);
    let ep = &body["data"];
    assert_eq!(ep["title"], "First One");
    assert_eq!(ep["season"], 1);
    assert_eq!(ep["episode_number"], 1);
    assert_eq!(ep["youtube_id"], YT);
    // thumbnail_url riêng được ưu tiên, và không lộ ra dưới tên gốc.
    assert_eq!(ep["thumbnail"], "https://cdn.example.com/own.jpg");
    assert!(ep.get("thumbnail_url").is_none());
}

#[tokio::test]
async fn show_falls_back_to_youtube_thumbnail_or_null() {
    let pool = common::migrated_db().await;
    seed(&pool).await;
    let (_, yt) = common::get_json(pool.clone(), "/api/episodes/s1-e2").await;
    let (_, plain) = common::get_json(pool, "/api/episodes/s1-special").await;

    assert_eq!(
        yt["data"]["thumbnail"],
        format!("https://i.ytimg.com/vi/{YT}/hqdefault.jpg")
    );
    assert_eq!(plain["data"]["episode_number"], Value::Null);
    assert_eq!(plain["data"]["youtube_id"], Value::Null);
    assert_eq!(plain["data"]["thumbnail"], Value::Null);
}

#[tokio::test]
async fn show_hides_unpublished_and_missing() {
    let pool = common::migrated_db().await;
    seed(&pool).await;
    let (hidden, _) = common::get_json(pool.clone(), "/api/episodes/s1-hidden").await;
    let (missing, body) = common::get_json(pool, "/api/episodes/nope").await;

    assert_eq!(hidden, StatusCode::NOT_FOUND);
    assert_eq!(missing, StatusCode::NOT_FOUND);
    assert_eq!(body["error"]["code"], "not_found");
}
