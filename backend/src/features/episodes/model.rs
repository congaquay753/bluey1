use chrono::{DateTime, Utc};
use serde::Serialize;
use uuid::Uuid;

use super::youtube::youtube_id;

/// Một dòng bảng `episodes`, đúng như trong DB.
#[derive(Debug, Clone, sqlx::FromRow)]
pub struct EpisodeRow {
    pub id: Uuid,
    pub slug: String,
    pub title: String,
    pub season: i32,
    pub episode_number: Option<i32>,
    pub description: Option<String>,
    pub video_url: Option<String>,
    pub thumbnail_url: Option<String>,
    pub sort_order: i32,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// JSON trả cho client: thêm `youtube_id` và `thumbnail` đã tính sẵn, không có `thumbnail_url`.
#[derive(Debug, Clone, Serialize)]
pub struct Episode {
    pub id: Uuid,
    pub slug: String,
    pub title: String,
    pub season: i32,
    pub episode_number: Option<i32>,
    pub description: Option<String>,
    pub video_url: Option<String>,
    pub youtube_id: Option<String>,
    pub thumbnail: Option<String>,
    pub sort_order: i32,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl From<EpisodeRow> for Episode {
    fn from(row: EpisodeRow) -> Self {
        let youtube_id = row.video_url.as_deref().and_then(youtube_id);
        // Ưu tiên ảnh tự đặt; không có thì lấy ảnh của YouTube; không có nữa thì null.
        let thumbnail = row
            .thumbnail_url
            .filter(|url| !url.trim().is_empty())
            .or_else(|| {
                youtube_id
                    .as_ref()
                    .map(|id| format!("https://i.ytimg.com/vi/{id}/hqdefault.jpg"))
            });

        Self {
            id: row.id,
            slug: row.slug,
            title: row.title,
            season: row.season,
            episode_number: row.episode_number,
            description: row.description,
            video_url: row.video_url,
            youtube_id,
            thumbnail,
            sort_order: row.sort_order,
            created_at: row.created_at,
            updated_at: row.updated_at,
        }
    }
}
