# Bluekey Episodes Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Thư viện tập phim: API `/api/episodes` (lọc mùa, danh sách mùa, chi tiết) và trang `/episodes`, `/episodes/[slug]` nhúng YouTube.

**Architecture:** Chép khuôn `characters`. Backend có `features/episodes/{mod,model,repo,youtube}.rs`; `youtube.rs` chuẩn hóa link thành `youtube_id` và `thumbnail` ngay ở API. Frontend gồm `lib/api/episodes.ts`, `components/episodes/*` và 2 route trong `app/episodes`, tất cả là Server Component.

**Tech Stack:** Rust 2024, axum 0.8, sqlx 0.8 (Postgres), tokio; Next.js 16.5.1 App Router, React 19, TypeScript, Tailwind v4.

**Spec:** `docs/superpowers/specs/2026-12-17-bluekey-episodes-design.md`

## Global Constraints

- **Quy tắc pooler:** mọi query gọi `.persistent(false)` và chạy trong `pool.begin()` … `tx.commit()` (Supabase Transaction Pooler 6543).
- **Vỏ phản hồi:**
  - Thành công: `{"data": ...}` qua `crate::response::ok`.
  - Lỗi: `AppError` (`NotFound` → 404 `not_found`; `BadRequest(msg)` → 400 `bad_request`).
- **Message khi `season` sai:** đúng chuỗi `"season must be a positive integer"`.
- **Thứ tự danh sách:** đúng `ORDER BY season, episode_number, sort_order, title`.
- **Thumbnail YouTube:** đúng dạng `https://i.ytimg.com/vi/<id>/hqdefault.jpg`.
- **Iframe:** `https://www.youtube-nocookie.com/embed/<id>`.
- **ID YouTube:** đúng 11 ký tự `[A-Za-z0-9_-]`.
- **JSON:** không trả trường `thumbnail_url`.
- **Không thêm** crate Rust, package npm hay framework test frontend.
- **Test backend:**
  - Chỉ dùng `TEST_DATABASE_URL` (mặc định Docker `localhost:54329`), không bao giờ dùng `DATABASE_URL`.
  - Trước khi test chạy `docker compose -f docker-compose.test.yml up -d` trong `backend/`.
- **Frontend:**
  - Copy tiếng Anh.
  - Màu, font, bo góc chỉ dùng token sẵn có: `bg-background`, `text-foreground`, `text-muted`, `bg-surface`, `border-border`, `brand-sky|blue|orange|cream|green`, `font-display`, `font-sans`, `rounded-card`.
- **Bí mật và lệnh git:**
  - Không in, đọc, `git add` file `backend/.env` hay `frontend/.env.local`.
  - Không commit file báo cáo tiếng Việt chưa track, cũng không commit việc xóa `h_ng_d_n_phase_1_...md`. Luôn `git add` từng file cụ thể, không dùng `git add -A` hay `git add .`.
  - Không `git push`; controller hỏi người dùng rồi mới push.
- **Commit:** message kết thúc bằng dòng `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`.

---

### Task 1: `youtube_id` — tách ID video từ link

**Files:**
- Create: `backend/src/features/episodes/youtube.rs`
- Create: `backend/src/features/episodes/mod.rs` (tạm chỉ khai báo module)
- Modify: `backend/src/features/mod.rs`

**Interfaces:**
- Produces: `crate::features::episodes::youtube::youtube_id(url: &str) -> Option<String>`, dùng ở Task 2.

- [ ] **Step 1: Tạo module và viết test trước**

`backend/src/features/mod.rs`:
```rust
pub mod characters;
pub mod episodes;
pub mod health;
```

`backend/src/features/episodes/mod.rs` (Task 2 sẽ thay toàn bộ file này):
```rust
//! Tính năng episodes (làm theo khuôn characters).
pub mod youtube;
```

`backend/src/features/episodes/youtube.rs`, viết phần test và một stub trả `None`:
```rust
//! Lấy ID video YouTube từ link do người nhập nội dung dán vào. Chỉ dùng thư viện chuẩn.

/// Trả ID (11 ký tự `[A-Za-z0-9_-]`) nếu `url` là link video YouTube, ngược lại `None`.
pub fn youtube_id(_url: &str) -> Option<String> {
    None
}

#[cfg(test)]
mod tests {
    use super::youtube_id;

    const ID: &str = "79kAGBWc18w";

    fn ok(url: &str) {
        assert_eq!(youtube_id(url).as_deref(), Some(ID), "url: {url}");
    }

    fn none(url: &str) {
        assert_eq!(youtube_id(url), None, "url: {url}");
    }

    #[test]
    fn accepts_watch_links_with_extra_params() {
        ok("https://www.youtube.com/watch?v=79kAGBWc18w&list=RD79kAGBWc18w");
        ok("https://youtube.com/watch?v=79kAGBWc18w");
        ok("https://www.youtube.com/watch?feature=share&v=79kAGBWc18w&t=42");
        ok("http://m.youtube.com/watch?v=79kAGBWc18w");
        ok("  https://www.youtube.com/watch?v=79kAGBWc18w#comments  ");
    }

    #[test]
    fn accepts_short_embed_and_shorts_links() {
        ok("https://youtu.be/79kAGBWc18w");
        ok("https://youtu.be/79kAGBWc18w?si=abc123");
        ok("https://www.youtube.com/embed/79kAGBWc18w");
        ok("https://www.youtube-nocookie.com/embed/79kAGBWc18w?rel=0");
        ok("https://youtube.com/shorts/79kAGBWc18w");
    }

    #[test]
    fn rejects_other_hosts() {
        none("https://vimeo.com/123456789");
        none("https://evil.com/watch?v=79kAGBWc18w");
        none("https://youtube.com.evil.com/watch?v=79kAGBWc18w");
        none("https://youtu.be.evil.com/79kAGBWc18w");
    }

    #[test]
    fn rejects_bad_ids_and_missing_parts() {
        none("https://youtu.be/79kAGBWc18");
        none("https://youtu.be/79kAGBWc18wX");
        none("https://youtu.be/79kAGBWc18!");
        none("https://www.youtube.com/watch?list=RD79kAGBWc18w");
        none("https://www.youtube.com/watch");
        none("https://youtu.be/");
        none("youtube.com/watch?v=79kAGBWc18w");
        none("not a url");
        none("");
    }
}
```

- [ ] **Step 2: Chạy test, xác nhận FAIL**

Run (trong `backend/`): `cargo test --lib youtube`
Expected: 2 test `accepts_*` FAIL (`left: None, right: Some("79kAGBWc18w")`); 2 test `rejects_*` PASS.

- [ ] **Step 3: Cài đặt**

Thay stub `youtube_id` bằng (giữ nguyên module `tests`):
```rust
/// Trả ID (11 ký tự `[A-Za-z0-9_-]`) nếu `url` là link video YouTube, ngược lại `None`.
///
/// Nhận: `youtube.com/watch?v=ID` (kể cả `m.` và tham số thừa như `&list=`), `youtu.be/ID`,
/// `youtube.com/embed/ID`, `youtube.com/shorts/ID`, `youtube-nocookie.com/embed/ID`.
pub fn youtube_id(url: &str) -> Option<String> {
    let url = url.trim();
    let rest = url
        .strip_prefix("https://")
        .or_else(|| url.strip_prefix("http://"))?;
    let rest = rest.split('#').next().unwrap_or_default();
    let (host, path_and_query) = rest.split_once('/').unwrap_or((rest, ""));
    let host = host.strip_prefix("www.").unwrap_or(host);
    let (path, query) = path_and_query
        .split_once('?')
        .unwrap_or((path_and_query, ""));

    let candidate = match host {
        "youtu.be" => first_segment(path),
        "youtube.com" | "m.youtube.com" => {
            if path == "watch" {
                query.split('&').find_map(|pair| pair.strip_prefix("v="))
            } else {
                path.strip_prefix("embed/")
                    .or_else(|| path.strip_prefix("shorts/"))
                    .and_then(first_segment)
            }
        }
        "youtube-nocookie.com" => path.strip_prefix("embed/").and_then(first_segment),
        _ => None,
    }?;

    is_valid_id(candidate).then(|| candidate.to_string())
}

fn first_segment(path: &str) -> Option<&str> {
    path.split('/').next()
}

fn is_valid_id(id: &str) -> bool {
    id.len() == 11
        && id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}
```

- [ ] **Step 4: Chạy test, xác nhận PASS, kiểm tra lint**

Run: `cargo test --lib youtube`
Expected: `test result: ok. 4 passed`

Run: `cargo clippy --all-targets -- -D warnings` rồi `cargo fmt --check`
Expected: không có cảnh báo; fmt không in gì. Nếu fmt báo khác biệt, chạy `cargo fmt` rồi kiểm tra lại.

- [ ] **Step 5: Commit**

```bash
git add backend/src/features/mod.rs backend/src/features/episodes/mod.rs backend/src/features/episodes/youtube.rs
git commit -m "feat(api): parse YouTube video ids from episode links

Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>"
```

---

### Task 2: API episodes — model, repo, routes, test tích hợp

**Files:**
- Create: `backend/src/features/episodes/model.rs`
- Create: `backend/src/features/episodes/repo.rs`
- Modify: `backend/src/features/episodes/mod.rs` (thay toàn bộ)
- Modify: `backend/src/lib.rs` (thêm 1 dòng merge)
- Create: `backend/tests/episodes.rs`
- Modify: `backend/tests/pooler.rs`
- Modify: `backend/seeds/dev.sql`

**Interfaces:**
- Consumes: `youtube::youtube_id(url: &str) -> Option<String>` (Task 1); `crate::{error::AppError, response::ok, state::AppState}`; test helper `common::migrated_db()`, `common::get_json(pool, uri) -> (StatusCode, serde_json::Value)`, `common::pooler_url_for(&pool)`.
- Produces (frontend dùng ở Task 3–4):
  - `GET /api/episodes[?season=n]` → `{"data":[Episode]}`
  - `GET /api/episodes/seasons` → `{"data":[i32]}`
  - `GET /api/episodes/{slug}` → `{"data":Episode}` | 404
  - Trường của `Episode`: `id, slug, title, season, episode_number|null, description|null, video_url|null, youtube_id|null, thumbnail|null, sort_order, created_at, updated_at`

- [ ] **Step 1: Viết test tích hợp (FAIL)**

`backend/tests/episodes.rs`:
```rust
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
```

Run (trong `backend/`): `docker compose -f docker-compose.test.yml up -d` rồi `cargo test --test episodes`
Expected: FAIL. Route chưa có nên các request trả 404 và test assert sai.

- [ ] **Step 2: Model**

`backend/src/features/episodes/model.rs`:
```rust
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
```

- [ ] **Step 3: Repo (theo quy tắc pooler)**

`backend/src/features/episodes/repo.rs`:
```rust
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
```

- [ ] **Step 4: Routes và đăng ký**

`backend/src/features/episodes/mod.rs` (thay toàn bộ nội dung):
```rust
//! Thư viện tập phim (làm theo khuôn characters).
mod model;
mod repo;
pub mod youtube;

pub use model::Episode;

use axum::{
    Router,
    extract::{Path, Query, State},
    response::IntoResponse,
    routing::get,
};
use serde::Deserialize;

use crate::{error::AppError, response::ok, state::AppState};

pub fn routes() -> Router<AppState> {
    // `/episodes/seasons` là đường dẫn cố định, axum ưu tiên nó hơn `/episodes/{slug}`.
    Router::new()
        .route("/episodes", get(list))
        .route("/episodes/seasons", get(seasons))
        .route("/episodes/{slug}", get(show))
}

/// `season` đọc dạng chuỗi rồi tự parse, để lỗi trả về theo vỏ JSON của dự án
/// (lỗi parse của axum là text thuần).
#[derive(Debug, Deserialize)]
struct ListQuery {
    season: Option<String>,
}

async fn list(
    State(state): State<AppState>,
    Query(query): Query<ListQuery>,
) -> Result<impl IntoResponse, AppError> {
    let season = query.season.as_deref().map(parse_season).transpose()?;
    let items = repo::list_published(&state.pool, season).await?;
    Ok(ok(items))
}

async fn seasons(State(state): State<AppState>) -> Result<impl IntoResponse, AppError> {
    let items = repo::list_seasons(&state.pool).await?;
    Ok(ok(items))
}

async fn show(
    State(state): State<AppState>,
    Path(slug): Path<String>,
) -> Result<impl IntoResponse, AppError> {
    let item = repo::find_published_by_slug(&state.pool, &slug)
        .await?
        .ok_or(AppError::NotFound)?;
    Ok(ok(item))
}

fn parse_season(raw: &str) -> Result<i32, AppError> {
    raw.parse::<i32>()
        .ok()
        .filter(|n| *n > 0)
        .ok_or_else(|| AppError::BadRequest("season must be a positive integer".to_string()))
}
```

`backend/src/lib.rs`, trong `build_app`, đổi:
```rust
    let api = Router::new()
        .merge(features::health::routes())
        .merge(features::characters::routes());
```
thành:
```rust
    let api = Router::new()
        .merge(features::health::routes())
        .merge(features::characters::routes())
        .merge(features::episodes::routes());
```

- [ ] **Step 5: Chạy test, xác nhận PASS**

Run: `cargo test --test episodes`
Expected: `test result: ok. 7 passed`

- [ ] **Step 6: Thêm episodes vào test pooler**

Trong `backend/tests/pooler.rs`, thay khối `sqlx::query(...)` seed và mảng `uris` thành:
```rust
    sqlx::query(
        "INSERT INTO characters (name, slug, role, sort_order, is_published)
         VALUES ('Amy', 'amy', 'Hero', 1, true)",
    )
    .execute(&direct)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO episodes (slug, title, season, episode_number, video_url, is_published)
         VALUES ('ep', 'Ep', 1, 1, 'https://youtu.be/79kAGBWc18w', true)",
    )
    .execute(&direct)
    .await
    .unwrap();
```
và
```rust
    let uris = [
        "/api/health",
        "/api/characters",
        "/api/characters/amy",
        "/api/episodes",
        "/api/episodes?season=1",
        "/api/episodes/seasons",
        "/api/episodes/ep",
    ];
```
Giữ nguyên phần còn lại; `i % uris.len()` vẫn chạy đúng với 30 request.

Run: `cargo test --test pooler`
Expected: `test result: ok. 1 passed`

- [ ] **Step 7: Seed dev cho DB local**

Thêm vào cuối `backend/seeds/dev.sql`:
```sql

INSERT INTO episodes (slug, title, season, episode_number, description, video_url, sort_order) VALUES
    ('episode-one', 'Episode One', 1, 1, 'A backyard full of games.', 'https://www.youtube.com/watch?v=79kAGBWc18w', 1),
    ('episode-two', 'Episode Two', 1, 2, 'A rainy day indoors.', NULL, 2),
    ('episode-three', 'Episode Three', 2, 1, 'A trip to the beach.', 'https://youtu.be/79kAGBWc18w', 3)
ON CONFLICT (slug) DO NOTHING;
```

- [ ] **Step 8: Toàn bộ kiểm tra backend**

Run: `cargo test` rồi `cargo clippy --all-targets -- -D warnings` rồi `cargo fmt --check`
Expected:
- Mọi test PASS: config, characters, episodes, health, migrations, pooler, unavailable, cùng unit test `youtube`.
- clippy sạch.
- fmt không in gì.

- [ ] **Step 9: Commit**

```bash
git add backend/src/features/episodes/mod.rs backend/src/features/episodes/model.rs backend/src/features/episodes/repo.rs backend/src/lib.rs backend/tests/episodes.rs backend/tests/pooler.rs backend/seeds/dev.sql
git commit -m "feat(api): add episodes list, season filter, seasons and detail endpoints

Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>"
```

---

### Task 3: Frontend — trang `/episodes` có bộ lọc mùa

**Files:**
- Modify: `frontend/src/lib/api/types.ts` (thêm type `Episode`)
- Create: `frontend/src/lib/api/episodes.ts`
- Create: `frontend/src/components/episodes/format.ts`
- Create: `frontend/src/components/episodes/EpisodeCard.tsx`
- Create: `frontend/src/components/episodes/EpisodeGrid.tsx`
- Create: `frontend/src/components/episodes/SeasonFilter.tsx`
- Create: `frontend/src/app/episodes/page.tsx`
- Modify: `frontend/src/config/site.ts`
- Modify: `frontend/next.config.ts`

**Interfaces:**
- Consumes: API của Task 2; `apiGet<T>(path)` và `ApiError` (code `"not_found"`) từ `@/lib/api/server`; `Card`, `Container`, `SmartImage` (prop `src: string | null | undefined`) từ `@/components/ui/*`.
- Produces (Task 4 dùng):
  - `getEpisode(slug: string): Promise<Episode | null>`
  - `episodeLabel(e: Pick<Episode, "season" | "episode_number">): string`
  - type `Episode`

Frontend không có framework test (Global Constraints). Chu trình kiểm tra của task này là lint, build và chạy thật ở Step 7.

- [ ] **Step 1: Type và API client**

Thêm vào cuối `frontend/src/lib/api/types.ts`:
```ts

export type Episode = {
  id: string;
  slug: string;
  title: string;
  season: number;
  episode_number: number | null;
  description: string | null;
  video_url: string | null;
  /** ID video YouTube do backend tách từ video_url; null nếu không phải link YouTube. */
  youtube_id: string | null;
  /** Ảnh đại diện: thumbnail_url, hoặc ảnh YouTube, hoặc null. */
  thumbnail: string | null;
  sort_order: number;
  created_at: string;
  updated_at: string;
};
```

`frontend/src/lib/api/episodes.ts`:
```ts
import { cache } from "react";

import { ApiError, apiGet } from "./server";
import type { Episode } from "./types";

export function getEpisodes(season?: number): Promise<Episode[]> {
  const query = season === undefined ? "" : `?season=${season}`;
  return apiGet<Episode[]>(`/episodes${query}`);
}

export function getSeasons(): Promise<number[]> {
  return apiGet<number[]>("/episodes/seasons");
}

/**
 * Tập theo slug, hoặc null nếu không có (404). Lỗi khác vẫn ném ra để error.tsx xử lý.
 * `cache` gộp lời gọi trùng trong cùng một request (generateMetadata và page).
 */
export const getEpisode = cache(async (slug: string): Promise<Episode | null> => {
  try {
    return await apiGet<Episode>(`/episodes/${encodeURIComponent(slug)}`);
  } catch (error) {
    if (error instanceof ApiError && error.code === "not_found") return null;
    throw error;
  }
});
```

- [ ] **Step 2: Helper hiển thị**

`frontend/src/components/episodes/format.ts`:
```ts
import type { Episode } from "@/lib/api/types";

type EpisodeNumbering = Pick<Episode, "season" | "episode_number">;

const MAX_SEASON = 2147483647; // giới hạn i32 của backend

/** Giá trị `?season=` hợp lệ (số nguyên dương) → số; còn lại → undefined (= không lọc). */
export function parseSeason(raw: string | string[] | undefined): number | undefined {
  if (typeof raw !== "string" || !/^\d+$/.test(raw)) return undefined;
  const season = Number(raw);
  return season > 0 && season <= MAX_SEASON ? season : undefined;
}

/** "S1 · E2", hoặc "S1" khi chưa có số tập. */
export function episodeCode({ season, episode_number }: EpisodeNumbering): string {
  return episode_number === null ? `S${season}` : `S${season} · E${episode_number}`;
}

/** "Season 1 · Episode 2", hoặc "Season 1" khi chưa có số tập. */
export function episodeLabel({ season, episode_number }: EpisodeNumbering): string {
  return episode_number === null
    ? `Season ${season}`
    : `Season ${season} · Episode ${episode_number}`;
}
```

- [ ] **Step 3: Component**

`frontend/src/components/episodes/EpisodeCard.tsx`:
```tsx
import Link from "next/link";

import { Card } from "@/components/ui/Card";
import { SmartImage } from "@/components/ui/SmartImage";
import type { Episode } from "@/lib/api/types";

import { episodeCode } from "./format";

export function EpisodeCard({ episode }: { episode: Episode }) {
  return (
    <Link href={`/episodes/${episode.slug}`} className="block">
      <Card>
        <div className="relative aspect-video bg-brand-cream">
          <SmartImage
            src={episode.thumbnail}
            alt=""
            fill
            sizes="(min-width: 1024px) 33vw, (min-width: 640px) 50vw, 100vw"
            className="object-cover"
          />
        </div>
        <div className="space-y-1 p-4">
          <p className="text-sm font-semibold text-brand-blue">{episodeCode(episode)}</p>
          <h3 className="font-display text-xl font-bold">{episode.title}</h3>
        </div>
      </Card>
    </Link>
  );
}
```

`frontend/src/components/episodes/EpisodeGrid.tsx`:
```tsx
import type { Episode } from "@/lib/api/types";

import { EpisodeCard } from "./EpisodeCard";

export function EpisodeGrid({ episodes, emptyMessage }: { episodes: Episode[]; emptyMessage: string }) {
  if (episodes.length === 0) {
    return <p className="rounded-card bg-surface p-8 text-center text-muted">{emptyMessage}</p>;
  }

  return (
    <ul className="grid gap-4 sm:grid-cols-2 lg:grid-cols-3">
      {episodes.map((episode) => (
        <li key={episode.id}>
          <EpisodeCard episode={episode} />
        </li>
      ))}
    </ul>
  );
}
```

`frontend/src/components/episodes/SeasonFilter.tsx`:
```tsx
import Link from "next/link";

type FilterItem = { label: string; href: string; season: number | undefined };

/** Hàng link lọc mùa. `active` undefined = đang xem tất cả. */
export function SeasonFilter({ seasons, active }: { seasons: number[]; active: number | undefined }) {
  const items: FilterItem[] = [
    { label: "All", href: "/episodes", season: undefined },
    ...seasons.map((season) => ({
      label: `Season ${season}`,
      href: `/episodes?season=${season}`,
      season,
    })),
  ];

  return (
    <nav aria-label="Filter by season">
      <ul className="flex flex-wrap gap-2">
        {items.map((item) => {
          const isActive = item.season === active;
          return (
            <li key={item.href}>
              <Link
                href={item.href}
                aria-current={isActive ? "page" : undefined}
                className={`inline-block rounded-full border px-4 py-1.5 font-display font-semibold transition ${
                  isActive
                    ? "border-brand-blue bg-brand-blue text-white"
                    : "border-border bg-background hover:border-brand-blue hover:text-brand-blue"
                }`}
              >
                {item.label}
              </Link>
            </li>
          );
        })}
      </ul>
    </nav>
  );
}
```

- [ ] **Step 4: Trang danh sách**

`frontend/src/app/episodes/page.tsx`:
```tsx
import type { Metadata } from "next";

import { EpisodeGrid } from "@/components/episodes/EpisodeGrid";
import { parseSeason } from "@/components/episodes/format";
import { SeasonFilter } from "@/components/episodes/SeasonFilter";
import { Container } from "@/components/ui/Container";
import { getEpisodes, getSeasons } from "@/lib/api/episodes";

export const metadata: Metadata = { title: "Episodes" };

export default async function EpisodesPage({ searchParams }: PageProps<"/episodes">) {
  const season = parseSeason((await searchParams).season);
  const [seasons, episodes] = await Promise.all([getSeasons(), getEpisodes(season)]);

  return (
    <Container className="space-y-6 py-10">
      <h1 className="font-display text-3xl font-bold sm:text-4xl">Episodes</h1>
      <SeasonFilter seasons={seasons} active={season} />
      <EpisodeGrid
        episodes={episodes}
        emptyMessage={season === undefined ? "No episodes yet." : "No episodes in this season yet."}
      />
    </Container>
  );
}
```
(`PageProps` là type toàn cục Next 16 tạo ra lúc `next dev`/`next build`, giống `LayoutProps` trong `layout.tsx`.)

- [ ] **Step 5: Menu và ảnh YouTube**

`frontend/src/config/site.ts`, đổi dòng `nav` thành:
```ts
  nav: [
    { label: "Home", href: "/" },
    { label: "Episodes", href: "/episodes" },
  ],
```

`frontend/next.config.ts`, trong `images.remotePatterns`, thêm phần tử thứ hai sau phần tử Supabase:
```ts
      // Ảnh đại diện tập phim do backend lấy từ YouTube.
      {
        protocol: "https",
        hostname: "i.ytimg.com",
        pathname: "/vi/**",
      },
```

- [ ] **Step 6: Lint và build**

Run (trong `frontend/`): `npm run lint` rồi `npm run build`
Expected:
- lint không có lỗi.
- build thành công, danh sách route có `ƒ /episodes`.

- [ ] **Step 7: Chạy thật với backend local và DB Docker**

Dựng DB dev trong container Postgres test (cổng 54329). Lệnh này không chạm tới Supabase và không đọc `backend/.env`:
```bash
cd backend
docker compose -f docker-compose.test.yml up -d
docker exec backend-test-db-1 psql -U postgres -c "DROP DATABASE IF EXISTS bluekey_dev" -c "CREATE DATABASE bluekey_dev"
for f in migrations/*.sql seeds/dev.sql; do docker exec -i backend-test-db-1 psql -v ON_ERROR_STOP=1 -U postgres -d bluekey_dev < "$f"; done
```
Chạy backend ở nền, cổng 8081. Biến môi trường đặt sẵn sẽ thắng `.env`, vì dotenvy không ghi đè biến đã có:
```bash
DATABASE_URL=postgres://postgres:postgres@localhost:54329/bluekey_dev ALLOWED_ORIGINS= PORT=8081 cargo run --bin server
```
Chạy frontend đã build ở nền, cổng 3100 (biến `API_URL` đặt sẵn sẽ thắng `.env.local`):
```bash
cd frontend
API_URL=http://localhost:8081 npx next start -p 3100
```
Kiểm tra bằng `curl -s` (HTML render trên server):
- `http://localhost:3100/episodes`
  - Có "Episode One", "Episode Two", "Episode Three".
  - Có `aria-current="page"` ở link "All".
  - Có link "Episodes" trong header.
- `http://localhost:3100/episodes?season=2`
  - Chỉ có "Episode Three".
  - Link `/episodes?season=2` có `aria-current="page"`.
- `http://localhost:3100/episodes?season=abc`: cả 3 tập, "All" đang chọn.
- `http://localhost:3100/episodes?season=7`: có "No episodes in this season yet."
- HTML của `/episodes` có ảnh qua `/_next/image?url=https%3A%2F%2Fi.ytimg.com%2Fvi%2F79kAGBWc18w%2Fhqdefault.jpg`.

Xong thì dừng đúng 2 tiến trình vừa khởi động, theo PID của chúng. Ghi kết quả vào file report.

- [ ] **Step 8: Commit**

```bash
git add frontend/src/lib/api/types.ts frontend/src/lib/api/episodes.ts frontend/src/components/episodes/format.ts frontend/src/components/episodes/EpisodeCard.tsx frontend/src/components/episodes/EpisodeGrid.tsx frontend/src/components/episodes/SeasonFilter.tsx frontend/src/app/episodes/page.tsx frontend/src/config/site.ts frontend/next.config.ts
git commit -m "feat(web): add episodes page with season filter

Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>"
```

---

### Task 4: Frontend — trang chi tiết `/episodes/[slug]` nhúng YouTube

**Files:**
- Create: `frontend/src/components/episodes/YouTubeEmbed.tsx`
- Create: `frontend/src/app/episodes/[slug]/page.tsx`

**Interfaces:**
- Consumes:
  - `getEpisode(slug): Promise<Episode | null>` từ `@/lib/api/episodes`. Đã bọc `react` `cache`, nên gọi 2 lần trong một request chỉ fetch 1 lần.
  - `episodeLabel` từ `@/components/episodes/format`.
  - `Container` từ `@/components/ui/Container`.
  - type `Episode`.
  - Ba file này đều có từ Task 3.
- Produces: route `/episodes/[slug]`.

- [ ] **Step 1: Component nhúng video**

`frontend/src/components/episodes/YouTubeEmbed.tsx`:
```tsx
/** Nhúng video YouTube qua youtube-nocookie (không đặt cookie theo dõi trước khi người xem bấm phát). */
export function YouTubeEmbed({ id, title }: { id: string; title: string }) {
  return (
    <div className="relative aspect-video overflow-hidden rounded-card bg-foreground">
      <iframe
        src={`https://www.youtube-nocookie.com/embed/${encodeURIComponent(id)}`}
        title={title}
        loading="lazy"
        allow="accelerometer; autoplay; clipboard-write; encrypted-media; gyroscope; picture-in-picture; web-share"
        referrerPolicy="strict-origin-when-cross-origin"
        allowFullScreen
        className="absolute inset-0 h-full w-full"
      />
    </div>
  );
}
```

- [ ] **Step 2: Trang chi tiết**

`frontend/src/app/episodes/[slug]/page.tsx`:
```tsx
import type { Metadata } from "next";
import Link from "next/link";
import { notFound } from "next/navigation";

import { episodeLabel } from "@/components/episodes/format";
import { YouTubeEmbed } from "@/components/episodes/YouTubeEmbed";
import { Container } from "@/components/ui/Container";
import { getEpisode } from "@/lib/api/episodes";
import type { Episode } from "@/lib/api/types";

type Props = PageProps<"/episodes/[slug]">;

export async function generateMetadata({ params }: Props): Promise<Metadata> {
  const episode = await getEpisode((await params).slug);
  // Template trong layout.tsx thêm " | Bluekey".
  return episode ? { title: episode.title } : {};
}

export default async function EpisodePage({ params }: Props) {
  const episode = await getEpisode((await params).slug);
  if (!episode) notFound();

  return (
    <Container className="py-10">
      <article className="mx-auto max-w-4xl space-y-6">
        <Link href="/episodes" className="font-semibold text-brand-blue hover:underline">
          ← All episodes
        </Link>
        <header className="space-y-1">
          <p className="font-semibold text-brand-blue">{episodeLabel(episode)}</p>
          <h1 className="font-display text-3xl font-bold sm:text-4xl">{episode.title}</h1>
        </header>
        <EpisodeVideo episode={episode} />
        {episode.description && <p className="text-lg leading-relaxed">{episode.description}</p>}
      </article>
    </Container>
  );
}

/** YouTube → nhúng; link khác → nút mở tab mới; không có link → "Video coming soon". */
function EpisodeVideo({ episode }: { episode: Episode }) {
  if (episode.youtube_id) {
    return <YouTubeEmbed id={episode.youtube_id} title={episode.title} />;
  }
  if (episode.video_url) {
    return (
      <a
        href={episode.video_url}
        target="_blank"
        rel="noopener noreferrer"
        className="inline-block rounded-full bg-brand-orange px-5 py-2 font-display font-semibold text-white transition hover:brightness-110"
      >
        Watch video ↗
      </a>
    );
  }
  return (
    <div className="flex aspect-video items-center justify-center rounded-card bg-surface font-display text-xl text-muted">
      Video coming soon
    </div>
  );
}
```

- [ ] **Step 3: Lint và build**

Run (trong `frontend/`): `npm run lint` rồi `npm run build`
Expected:
- lint sạch.
- build OK, danh sách route có `ƒ /episodes/[slug]`.

- [ ] **Step 4: Chạy thật**

Dựng DB `bluekey_dev`, chạy backend cổng 8081 và frontend cổng 3100, đúng như Task 3 Step 7. Rồi kiểm tra:
- `curl -s http://localhost:3100/episodes/episode-one`
  - Có `<iframe` với `src="https://www.youtube-nocookie.com/embed/79kAGBWc18w"`.
  - Có `allowFullScreen` (trong HTML là `allowfullscreen`).
  - Có "Season 1 · Episode 1".
  - Có "← All episodes".
  - Có `<title>Episode One | Bluekey</title>`.
- `curl -s http://localhost:3100/episodes/episode-two`: có "Video coming soon", không có `<iframe`.
- `curl -s -o /dev/null -w "%{http_code}" http://localhost:3100/episodes/khong-co`: in `404`. HTML có "Page not found".
- Edge headless: `"/c/Program Files (x86)/Microsoft/Edge/Application/msedge.exe" --headless --disable-gpu --dump-dom http://localhost:3100/episodes/episode-one`. DOM sau khi chạy JS phải vẫn có iframe `youtube-nocookie`.

Xong thì dừng đúng 2 tiến trình vừa khởi động. Ghi kết quả vào report.

- [ ] **Step 5: Commit**

```bash
git add frontend/src/components/episodes/YouTubeEmbed.tsx "frontend/src/app/episodes/[slug]/page.tsx"
git commit -m "feat(web): add episode detail page with YouTube embed

Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>"
```

---

### Task 5: Triển khai và cập nhật dữ liệu (controller tự làm, có cổng hỏi người dùng)

Task này không giao cho subagent. Mỗi bước đánh dấu **HỎI** phải chờ người dùng đồng ý.

- [ ] **Step 1 (HỎI): Push backend.** `git push origin main` (commit của Task 1–2, cùng spec và plan). Vercel tự build `bluey1-backend`.
- [ ] **Step 2: Kiểm tra backend production** (dùng `MSYS_NO_PATHCONV=1` trong Git Bash):
  - `curl -s https://bluey1-backend.vercel.app/api/episodes`: 200, có 2 tập.
  - `/api/episodes?season=1`: 200.
  - `/api/episodes/seasons`: 200, `{"data":[1]}`.
  - `/api/episodes/keepy-uppy`: 200.
  - `/api/episodes?season=abc`: 400 `bad_request`.
  - 30 request đồng thời luân phiên qua các URI trên: không có lỗi 5xx.
- [ ] **Step 3 (HỎI): Cập nhật dữ liệu Supabase.**
  - Backup trước: `SELECT * FROM episodes WHERE slug IN ('keepy-uppy','grannies')`, ghi ra `C:\Users\admin\bluekey-episodes-backup-20261217.json`.
  - Rồi chạy:
    ```sql
    UPDATE episodes
    SET video_url = 'https://www.youtube.com/watch?v=79kAGBWc18w&list=RD79kAGBWc18w',
        thumbnail_url = NULL
    WHERE slug IN ('keepy-uppy', 'grannies');
    ```
  - Kỳ vọng `UPDATE 2`. Kiểm tra API thấy `youtube_id = "79kAGBWc18w"` và `thumbnail` trỏ `i.ytimg.com`.
  - Khi in kết quả, che mọi chuỗi kết nối postgres.
- [ ] **Step 4 (HỎI): Push frontend.** Push commit của Task 3–4. Vercel tự build `bluey1-web`.
- [ ] **Step 5: Kiểm tra frontend production:**
  - `https://bluey1-web.vercel.app/episodes`: 200, có 2 tập và ảnh `i.ytimg.com`.
  - `?season=1` hoạt động.
  - `/episodes/keepy-uppy`: có iframe nocookie.
  - `/episodes/khong-co`: 404.
  - `/api/episodes` qua rewrite: 200.
  - 30 request đồng thời tới `/episodes`: đều 200.
- [ ] **Step 6:** Ghi ledger `.superpowers/sdd/progress.md`; báo người dùng kết quả kèm link production.
