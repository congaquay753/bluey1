//! QUY TẮC (Supabase Transaction Pooler, cổng 6543), feature mới copy file này thì giữ nguyên:
//! 1. Mọi query phải gọi `.persistent(false)`: pooler không dùng được prepared statement có tên.
//! 2. Chạy query trong `pool.begin()` ... `commit()`: sqlx gửi Parse và Bind ở hai lượt Sync khác
//!    nhau; ngoài transaction, pooler có thể đổi kết nối server giữa hai lượt đó.

use sqlx::PgPool;

use super::model::Activity;

const COLUMNS: &str = "id, slug, title, category, description, file_url, preview_url, \
                       sort_order, created_at, updated_at";

/// `category = None` → mọi category. So khớp bỏ khoảng trắng hai đầu, không phân biệt hoa thường.
pub async fn list_published(
    pool: &PgPool,
    category: Option<&str>,
) -> Result<Vec<Activity>, sqlx::Error> {
    let mut tx = pool.begin().await?;
    let rows = sqlx::query_as::<_, Activity>(&format!(
        "SELECT {COLUMNS} FROM activities \
         WHERE is_published \
           AND ($1::text IS NULL OR lower(btrim(category)) = lower(btrim($1))) \
         ORDER BY sort_order, title"
    ))
    .bind(category)
    .persistent(false)
    .fetch_all(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(rows)
}

/// Category có activity đã publish; gộp khác biệt hoa thường/khoảng trắng.
/// Tên hiển thị lấy theo thứ tự byte (COLLATE "C") để kết quả như nhau trên mọi DB.
pub async fn list_categories(pool: &PgPool) -> Result<Vec<String>, sqlx::Error> {
    let mut tx = pool.begin().await?;
    let categories = sqlx::query_scalar::<_, String>(
        "SELECT min(btrim(category) COLLATE \"C\") FROM activities \
         WHERE is_published AND btrim(coalesce(category, '')) <> '' \
         GROUP BY lower(btrim(category)) \
         ORDER BY lower(btrim(category))",
    )
    .persistent(false)
    .fetch_all(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(categories)
}

pub async fn find_published_by_slug(
    pool: &PgPool,
    slug: &str,
) -> Result<Option<Activity>, sqlx::Error> {
    let mut tx = pool.begin().await?;
    let row = sqlx::query_as::<_, Activity>(&format!(
        "SELECT {COLUMNS} FROM activities WHERE is_published AND slug = $1"
    ))
    .bind(slug)
    .persistent(false)
    .fetch_optional(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(row)
}
