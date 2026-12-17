//! Kiểm tra migration 0002 trên dữ liệu "kiểu cũ" (giống DB Supabase hiện tại).
mod common;

const BASELINE: &str = include_str!("../migrations/0001_baseline.sql");
const CONTENT_FIELDS: &str = include_str!("../migrations/0002_content_fields.sql");

// DB trống: tự chạy từng file để chèn dữ liệu cũ ở giữa.
#[tokio::test]
async fn content_fields_backfills_legacy_rows_and_is_rerunnable() {
    let pool = common::empty_db().await;
    sqlx::raw_sql(BASELINE).execute(&pool).await.unwrap();
    sqlx::raw_sql(
        "INSERT INTO characters (name) VALUES ('Bingo Heeler!'), ('Bingo heeler'), ('???');
         INSERT INTO favorites (user_key, item_type, item_id)
         VALUES ('u1', 'character', '00000000-0000-0000-0000-000000000001'),
                ('u1', 'character', '00000000-0000-0000-0000-000000000001');",
    )
    .execute(&pool)
    .await
    .unwrap();

    sqlx::raw_sql(CONTENT_FIELDS).execute(&pool).await.unwrap();
    // Chạy lại lần 2 không được lỗi.
    sqlx::raw_sql(CONTENT_FIELDS).execute(&pool).await.unwrap();

    let mut slugs: Vec<String> = sqlx::query_scalar("SELECT slug FROM characters")
        .fetch_all(&pool)
        .await
        .unwrap();
    slugs.sort();
    assert_eq!(slugs, vec!["bingo-heeler", "bingo-heeler-2", "item"]);

    let favorites: i64 = sqlx::query_scalar("SELECT count(*) FROM favorites")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(favorites, 1, "duplicate favorites removed");

    let bad_type = sqlx::query(
        "INSERT INTO favorites (user_key, item_type, item_id)
         VALUES ('u2', 'song', gen_random_uuid())",
    )
    .execute(&pool)
    .await;
    assert!(bad_type.is_err(), "item_type CHECK enforced");
}
