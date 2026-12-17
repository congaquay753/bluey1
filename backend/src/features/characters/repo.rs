//! QUY TẮC (Supabase Transaction Pooler, cổng 6543), feature mới copy file này thì giữ nguyên:
//! 1. Mọi query phải gọi `.persistent(false)`: pooler không dùng được prepared statement có tên.
//! 2. Chạy query trong `pool.begin()` ... `commit()`: sqlx gửi Parse và Bind ở hai lượt Sync khác
//!    nhau; ngoài transaction, pooler có thể đổi kết nối server giữa hai lượt đó.

use sqlx::PgPool;

use super::model::Character;

const COLUMNS: &str = "id, slug, name, role, bio, image_url, sort_order, created_at, updated_at";

pub async fn list_published(pool: &PgPool) -> Result<Vec<Character>, sqlx::Error> {
    let mut tx = pool.begin().await?;
    let rows = sqlx::query_as::<_, Character>(&format!(
        "SELECT {COLUMNS} FROM characters WHERE is_published ORDER BY sort_order, name"
    ))
    .persistent(false)
    .fetch_all(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(rows)
}

pub async fn find_published_by_slug(
    pool: &PgPool,
    slug: &str,
) -> Result<Option<Character>, sqlx::Error> {
    let mut tx = pool.begin().await?;
    let row = sqlx::query_as::<_, Character>(&format!(
        "SELECT {COLUMNS} FROM characters WHERE is_published AND slug = $1"
    ))
    .bind(slug)
    .persistent(false)
    .fetch_optional(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(row)
}
