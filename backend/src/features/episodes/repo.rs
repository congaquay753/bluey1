//! QUY TẮC (Supabase Transaction Pooler, cổng 6543), feature mới copy file này thì giữ nguyên:
//! 1. Mọi query phải gọi `.persistent(false)`: pooler không dùng được prepared statement có tên.
//! 2. Chạy query trong `pool.begin()` ... `commit()`: sqlx gửi Parse và Bind ở hai lượt Sync khác
//!    nhau; ngoài transaction, pooler có thể đổi kết nối server giữa hai lượt đó.

use sqlx::PgPool;

use super::model::{Episode, EpisodeRow};

const COLUMNS: &str = "id, slug, title, season, episode_number, description, video_url, \
                       thumbnail_url, sort_order, created_at, updated_at";

/// `season = None` → mọi mùa.
pub async fn list_published(
    pool: &PgPool,
    season: Option<i32>,
) -> Result<Vec<Episode>, sqlx::Error> {
    let mut tx = pool.begin().await?;
    let rows = sqlx::query_as::<_, EpisodeRow>(&format!(
        "SELECT {COLUMNS} FROM episodes \
         WHERE is_published AND ($1::int IS NULL OR season = $1) \
         ORDER BY season, episode_number, sort_order, title"
    ))
    .bind(season)
    .persistent(false)
    .fetch_all(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(rows.into_iter().map(Episode::from).collect())
}

pub async fn list_seasons(pool: &PgPool) -> Result<Vec<i32>, sqlx::Error> {
    let mut tx = pool.begin().await?;
    let seasons = sqlx::query_scalar::<_, i32>(
        "SELECT DISTINCT season FROM episodes WHERE is_published ORDER BY season",
    )
    .persistent(false)
    .fetch_all(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(seasons)
}

pub async fn find_published_by_slug(
    pool: &PgPool,
    slug: &str,
) -> Result<Option<Episode>, sqlx::Error> {
    let mut tx = pool.begin().await?;
    let row = sqlx::query_as::<_, EpisodeRow>(&format!(
        "SELECT {COLUMNS} FROM episodes WHERE is_published AND slug = $1"
    ))
    .bind(slug)
    .persistent(false)
    .fetch_optional(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(row.map(Episode::from))
}
