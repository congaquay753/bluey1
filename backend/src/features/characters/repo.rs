use sqlx::PgPool;

use super::model::Character;

const COLUMNS: &str = "id, slug, name, role, bio, image_url, sort_order, created_at, updated_at";

pub async fn list_published(pool: &PgPool) -> Result<Vec<Character>, sqlx::Error> {
    sqlx::query_as::<_, Character>(&format!(
        "SELECT {COLUMNS} FROM characters WHERE is_published ORDER BY sort_order, name"
    ))
    .fetch_all(pool)
    .await
}

pub async fn find_published_by_slug(
    pool: &PgPool,
    slug: &str,
) -> Result<Option<Character>, sqlx::Error> {
    sqlx::query_as::<_, Character>(&format!(
        "SELECT {COLUMNS} FROM characters WHERE is_published AND slug = $1"
    ))
    .bind(slug)
    .fetch_optional(pool)
    .await
}
