# Bluekey Activities Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Thư viện activity:
- API `/api/activities`, có lọc category, cùng endpoint danh sách category và endpoint chi tiết.
- Trang `/activities` có bộ lọc category.
- Trang `/activities/[slug]` có ảnh xem trước và nút "Download ↗".
- Tách component lọc dùng chung `FilterLinks` và cho episodes dùng lại.

**Architecture:**
- Backend chép khuôn `characters` và `episodes`: `features/activities/{mod,model,repo}.rs`.
- Frontend chép khuôn `episodes`: `lib/api/activities.ts`, `components/activities/*` và hai route trong `app/activities`, tất cả là Server Component.
- Bộ lọc dạng link được gom vào `components/ui/FilterLinks.tsx` để hai tính năng dùng chung.

**Tech Stack:** Rust 2024, axum 0.8, sqlx 0.8 (Postgres), tokio; Next.js 16.5.1 App Router, React 19, TypeScript, Tailwind v4.

**Spec:** `docs/superpowers/specs/2026-12-18-bluekey-activities-design.md`

## Global Constraints

- **Quy tắc pooler:** mọi query gọi `.persistent(false)` và chạy trong `pool.begin()` … `tx.commit()` (Supabase Transaction Pooler 6543).
- **Vỏ phản hồi:**
  - Thành công: `{"data": ...}` qua `crate::response::ok`.
  - Lỗi: `AppError` (`NotFound` → 404 `not_found`; `BadRequest(msg)` → 400 `bad_request`).
- **Message khi `category` rỗng:** đúng chuỗi `"category must not be empty"`.
- **Thứ tự danh sách:** đúng `ORDER BY sort_order, title`.
- **So khớp category:** `lower(btrim(category)) = lower(btrim($1))`.
- **Tên hiển thị category:** `min(btrim(category) COLLATE "C")`, gộp theo `lower(btrim(category))`, sắp theo `lower(btrim(category))`. Bỏ NULL, bỏ chuỗi rỗng, chỉ tính activity đã publish.
- **JSON `Activity`:** `id, slug, title, category, description, file_url, preview_url, sort_order, created_at, updated_at`. Trả đúng như DB, không có trường tính thêm.
- **Không thêm** crate Rust, package npm hay framework test frontend. **Không sửa** `next.config.ts`.
- **Môi trường (người dùng chọn):**
  - **Không chạy web ở local**, cả backend server lẫn `next start`/`next dev`.
  - Docker chỉ dùng cho test tích hợp backend. Controller bật Docker trước task backend và tắt sau đó. Implementer không bật hay tắt Docker Desktop.
- **Test backend:** chỉ dùng `TEST_DATABASE_URL` (mặc định Docker `localhost:54329`), không bao giờ dùng `DATABASE_URL`.
- **Frontend:**
  - Copy tiếng Anh.
  - Màu, font, bo góc chỉ dùng token sẵn có: `bg-background`, `text-foreground`, `text-muted`, `bg-surface`, `border-border`, `brand-sky|blue|orange|cream|green`, `font-display`, `font-sans`, `rounded-card`.
- **Bí mật và lệnh git:**
  - Không in, đọc hay `git add` file `backend/.env` và `frontend/.env.local`.
  - Không commit file báo cáo tiếng Việt chưa track, không commit việc xóa `h_ng_d_n_phase_1_...md`, không commit ảnh chưa track trong `frontend/public/images/characters/`.
  - Chỉ `git add` từng file cụ thể, không dùng `-A` hay `.`.
  - Không `git push`.
- **Commit:** message kết thúc bằng dòng `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`.

---

### Task 1: API activities (model, repo, routes, test tích hợp)

**Files:**
- Create: `backend/src/features/activities/mod.rs`
- Create: `backend/src/features/activities/model.rs`
- Create: `backend/src/features/activities/repo.rs`
- Modify: `backend/src/features/mod.rs`
- Modify: `backend/src/lib.rs` (thêm 1 dòng merge)
- Create: `backend/tests/activities.rs`
- Modify: `backend/tests/pooler.rs`
- Modify: `backend/seeds/dev.sql`

**Interfaces:**
- Consumes:
  - `crate::{error::AppError, response::ok, state::AppState}`.
  - Test helper `common::migrated_db()`, `common::get_json(pool, uri) -> (StatusCode, serde_json::Value)`, `common::pooler_url_for(&pool)`.
- Produces (frontend dùng ở Task 3–4):
  - `GET /api/activities[?category=x]` → `{"data":[Activity]}`
  - `GET /api/activities/categories` → `{"data":[String]}`
  - `GET /api/activities/{slug}` → `{"data":Activity}` hoặc 404

- [ ] **Step 1: Viết test tích hợp (FAIL)**

`backend/tests/activities.rs`:
```rust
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
        vec!["colour-me", "apple-mask", "paper-boat", "blank-cat", "mystery"]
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
    for uri in ["/api/activities?category=", "/api/activities?category=%20%20"] {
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
```

Run (trong `backend/`, Docker đã được controller bật):
1. `docker compose -f docker-compose.test.yml up -d`
2. `cargo test --test activities`

Expected: FAIL. Route chưa có nên mọi request trả 404. Riêng `show_hides_unpublished_and_missing` có thể PASS sớm vì chỉ chờ 404.

- [ ] **Step 2: Model**

`backend/src/features/activities/model.rs`:
```rust
use chrono::{DateTime, Utc};
use serde::Serialize;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct Activity {
    pub id: Uuid,
    pub slug: String,
    pub title: String,
    pub category: Option<String>,
    pub description: Option<String>,
    pub file_url: Option<String>,
    pub preview_url: Option<String>,
    pub sort_order: i32,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}
```

- [ ] **Step 3: Repo (theo quy tắc pooler)**

`backend/src/features/activities/repo.rs`:
```rust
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
```

- [ ] **Step 4: Routes và đăng ký**

`backend/src/features/activities/mod.rs`:
```rust
//! Thư viện activity: tranh tô màu, đồ thủ công, trò chơi để tải về (làm theo khuôn episodes).
mod model;
mod repo;

pub use model::Activity;

use axum::{
    Router,
    extract::{Path, Query, State},
    response::IntoResponse,
    routing::get,
};
use serde::Deserialize;

use crate::{error::AppError, response::ok, state::AppState};

pub fn routes() -> Router<AppState> {
    // `/activities/categories` là đường dẫn cố định, axum ưu tiên nó hơn `/activities/{slug}`.
    Router::new()
        .route("/activities", get(list))
        .route("/activities/categories", get(categories))
        .route("/activities/{slug}", get(show))
}

/// `category` đọc dạng chuỗi rồi tự kiểm tra, để lỗi trả về theo vỏ JSON của dự án.
#[derive(Debug, Deserialize)]
struct ListQuery {
    category: Option<String>,
}

async fn list(
    State(state): State<AppState>,
    Query(query): Query<ListQuery>,
) -> Result<impl IntoResponse, AppError> {
    let category = query.category.as_deref().map(parse_category).transpose()?;
    let items = repo::list_published(&state.pool, category).await?;
    Ok(ok(items))
}

async fn categories(State(state): State<AppState>) -> Result<impl IntoResponse, AppError> {
    let items = repo::list_categories(&state.pool).await?;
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

fn parse_category(raw: &str) -> Result<&str, AppError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(AppError::BadRequest(
            "category must not be empty".to_string(),
        ));
    }
    Ok(trimmed)
}
```

`backend/src/features/mod.rs`:
```rust
pub mod activities;
pub mod characters;
pub mod episodes;
pub mod health;
```

`backend/src/lib.rs`, trong `build_app`, đổi:
```rust
    let api = Router::new()
        .merge(features::health::routes())
        .merge(features::characters::routes())
        .merge(features::episodes::routes());
```
thành:
```rust
    let api = Router::new()
        .merge(features::health::routes())
        .merge(features::characters::routes())
        .merge(features::episodes::routes())
        .merge(features::activities::routes());
```

- [ ] **Step 5: Chạy test, xác nhận PASS**

Run: `cargo test --test activities`
Expected: `test result: ok. 7 passed`

- [ ] **Step 6: Thêm activities vào test pooler**

Trong `backend/tests/pooler.rs`, ngay sau khối `sqlx::query(...)` chèn episode `'ep'`, thêm:
```rust
    sqlx::query(
        "INSERT INTO activities (slug, title, category, is_published)
         VALUES ('act', 'Act', 'Crafts', true)",
    )
    .execute(&direct)
    .await
    .unwrap();
```
và đổi mảng `uris` thành:
```rust
    let uris = [
        "/api/health",
        "/api/characters",
        "/api/characters/amy",
        "/api/episodes",
        "/api/episodes?season=1",
        "/api/episodes/seasons",
        "/api/episodes/ep",
        "/api/activities",
        "/api/activities?category=crafts",
        "/api/activities/categories",
        "/api/activities/act",
    ];
```
Không sửa gì khác.

Run: `cargo test --test pooler`
Expected: `test result: ok. 1 passed`

- [ ] **Step 7: Seed dev**

Thêm vào cuối `backend/seeds/dev.sql`:
```sql

INSERT INTO activities (slug, title, category, description, file_url, preview_url, sort_order) VALUES
    ('activity-one', 'Activity One', 'Colouring', 'A colouring page to print.', 'https://example.com/activity-one.pdf', NULL, 1),
    ('activity-two', 'Activity Two', 'Crafts', 'A simple paper craft.', NULL, NULL, 2),
    ('activity-three', 'Activity Three', 'Games', 'A game for two players.', 'https://example.com/activity-three.pdf', NULL, 3)
ON CONFLICT (slug) DO NOTHING;
```

- [ ] **Step 8: Toàn bộ kiểm tra backend**

Run: `cargo test` rồi `cargo clippy --all-targets -- -D warnings` rồi `cargo fmt --check`
Expected:
- Mọi test PASS: activities, characters, config, episodes, health, migrations, pooler, unavailable, cùng unit test youtube.
- clippy sạch.
- fmt không in gì. Nếu fmt báo khác biệt, chạy `cargo fmt` rồi kiểm tra lại.

- [ ] **Step 9: Commit**

```bash
git add backend/src/features/activities/mod.rs backend/src/features/activities/model.rs backend/src/features/activities/repo.rs backend/src/features/mod.rs backend/src/lib.rs backend/tests/activities.rs backend/tests/pooler.rs backend/seeds/dev.sql
git commit -m "feat(api): add activities list, category filter, categories and detail endpoints

Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>"
```

---

### Task 2: Component lọc dùng chung `FilterLinks`

**Files:**
- Create: `frontend/src/components/ui/FilterLinks.tsx`
- Modify: `frontend/src/components/episodes/SeasonFilter.tsx` (thay toàn bộ)

**Interfaces:**
- Produces (Task 3 dùng): `FilterLinks({ ariaLabel: string; items: FilterLinkItem[] })` với `type FilterLinkItem = { label: string; href: string; isActive: boolean }`, export từ `@/components/ui/FilterLinks`.
- `SeasonFilter({ seasons: number[]; active: number | undefined })` giữ nguyên chữ ký, nên `app/episodes/page.tsx` không phải sửa.

Không có framework test frontend và không chạy web local (Global Constraints). Chu trình kiểm tra của task này là lint và build, cộng với một phép so sánh chuỗi: class và cấu trúc thẻ phải giống hệt bản cũ.

- [ ] **Step 1: Component dùng chung**

`frontend/src/components/ui/FilterLinks.tsx`:
```tsx
import Link from "next/link";

export type FilterLinkItem = { label: string; href: string; isActive: boolean };

/** Hàng nút lọc dạng link (giữ trạng thái trong URL, không cần JS). Mục đang chọn có aria-current. */
export function FilterLinks({ ariaLabel, items }: { ariaLabel: string; items: FilterLinkItem[] }) {
  return (
    <nav aria-label={ariaLabel}>
      <ul className="flex flex-wrap gap-2">
        {items.map((item) => (
          <li key={item.href}>
            <Link
              href={item.href}
              aria-current={item.isActive ? "page" : undefined}
              className={`inline-block rounded-full border px-4 py-1.5 font-display font-semibold transition ${
                item.isActive
                  ? "border-brand-blue bg-brand-blue text-white"
                  : "border-border bg-background hover:border-brand-blue hover:text-brand-blue"
              }`}
            >
              {item.label}
            </Link>
          </li>
        ))}
      </ul>
    </nav>
  );
}
```

- [ ] **Step 2: `SeasonFilter` dùng `FilterLinks`**

`frontend/src/components/episodes/SeasonFilter.tsx` (thay toàn bộ):
```tsx
import { FilterLinks } from "@/components/ui/FilterLinks";

/** Hàng link lọc mùa. `active` undefined = đang xem tất cả. */
export function SeasonFilter({ seasons, active }: { seasons: number[]; active: number | undefined }) {
  return (
    <FilterLinks
      ariaLabel="Filter by season"
      items={[
        { label: "All", href: "/episodes", isActive: active === undefined },
        ...seasons.map((season) => ({
          label: `Season ${season}`,
          href: `/episodes?season=${season}`,
          isActive: season === active,
        })),
      ]}
    />
  );
}
```

- [ ] **Step 3: Lint và build**

Run (trong `frontend/`): `npm run lint` rồi `npm run build`
Expected: lint sạch; build thành công và danh sách route vẫn có `ƒ /episodes`, `ƒ /episodes/[slug]`.

- [ ] **Step 4: Commit**

```bash
git add frontend/src/components/ui/FilterLinks.tsx frontend/src/components/episodes/SeasonFilter.tsx
git commit -m "refactor(web): extract shared FilterLinks from SeasonFilter

Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>"
```

---

### Task 3: Frontend — trang `/activities` có bộ lọc category

**Files:**
- Modify: `frontend/src/lib/api/types.ts` (thêm type `Activity`)
- Create: `frontend/src/lib/api/activities.ts`
- Create: `frontend/src/components/activities/format.ts`
- Create: `frontend/src/components/activities/ActivityCard.tsx`
- Create: `frontend/src/components/activities/ActivityGrid.tsx`
- Create: `frontend/src/components/activities/CategoryFilter.tsx`
- Create: `frontend/src/app/activities/page.tsx`
- Modify: `frontend/src/config/site.ts`

**Interfaces:**
- Consumes:
  - API của Task 1.
  - `apiGet<T>(path)` và `ApiError` (có `.code`, ví dụ `"not_found"`) từ `@/lib/api/server`.
  - `FilterLinks` từ `@/components/ui/FilterLinks` (Task 2).
  - `Card`, `Container`, `SmartImage` (prop `src: string | null | undefined`) từ `@/components/ui/*`.
- Produces (Task 4 dùng): `getActivity(slug: string): Promise<Activity | null>` (đã bọc `react` `cache`) và type `Activity`.

- [ ] **Step 1: Type và API client**

Thêm vào cuối `frontend/src/lib/api/types.ts`:
```ts

export type Activity = {
  id: string;
  slug: string;
  title: string;
  category: string | null;
  description: string | null;
  /** File để tải (PDF/ảnh), mở ở tab mới. */
  file_url: string | null;
  /** Ảnh xem trước: Supabase Storage "media" hoặc /images/... */
  preview_url: string | null;
  sort_order: number;
  created_at: string;
  updated_at: string;
};
```

`frontend/src/lib/api/activities.ts`:
```ts
import { cache } from "react";

import { ApiError, apiGet } from "./server";
import type { Activity } from "./types";

export function getActivities(category?: string): Promise<Activity[]> {
  const query = category === undefined ? "" : `?category=${encodeURIComponent(category)}`;
  return apiGet<Activity[]>(`/activities${query}`);
}

export function getCategories(): Promise<string[]> {
  return apiGet<string[]>("/activities/categories");
}

/**
 * Activity theo slug, hoặc null nếu không có (404). Lỗi khác vẫn ném ra để error.tsx xử lý.
 * `cache` gộp lời gọi trùng trong cùng một request (generateMetadata và page).
 */
export const getActivity = cache(async (slug: string): Promise<Activity | null> => {
  try {
    return await apiGet<Activity>(`/activities/${encodeURIComponent(slug)}`);
  } catch (error) {
    if (error instanceof ApiError && error.code === "not_found") return null;
    throw error;
  }
});
```

- [ ] **Step 2: Helper đọc tham số**

`frontend/src/components/activities/format.ts`:
```ts
/** Giá trị `?category=` sau khi bỏ khoảng trắng; rỗng, mảng hoặc không có → undefined (= không lọc). */
export function parseCategory(raw: string | string[] | undefined): string | undefined {
  if (typeof raw !== "string") return undefined;
  const category = raw.trim();
  return category === "" ? undefined : category;
}

/** So category không phân biệt hoa thường (khớp cách backend lọc). */
export function sameCategory(a: string, b: string): boolean {
  return a.trim().toLowerCase() === b.trim().toLowerCase();
}
```

- [ ] **Step 3: Component**

`frontend/src/components/activities/ActivityCard.tsx`:
```tsx
import Link from "next/link";

import { Card } from "@/components/ui/Card";
import { SmartImage } from "@/components/ui/SmartImage";
import type { Activity } from "@/lib/api/types";

export function ActivityCard({ activity }: { activity: Activity }) {
  return (
    <Link href={`/activities/${activity.slug}`} className="block">
      <Card>
        <div className="relative aspect-[4/3] bg-brand-cream">
          <SmartImage
            src={activity.preview_url}
            alt=""
            fill
            sizes="(min-width: 1024px) 33vw, (min-width: 640px) 50vw, 100vw"
            className="object-contain p-3"
          />
        </div>
        <div className="space-y-1 p-4">
          {activity.category && (
            <p className="text-sm font-semibold text-brand-blue">{activity.category}</p>
          )}
          <h3 className="font-display text-xl font-bold">{activity.title}</h3>
        </div>
      </Card>
    </Link>
  );
}
```

`frontend/src/components/activities/ActivityGrid.tsx`:
```tsx
import type { Activity } from "@/lib/api/types";

import { ActivityCard } from "./ActivityCard";

export function ActivityGrid({ activities, emptyMessage }: { activities: Activity[]; emptyMessage: string }) {
  if (activities.length === 0) {
    return <p className="rounded-card bg-surface p-8 text-center text-muted">{emptyMessage}</p>;
  }

  return (
    <ul className="grid gap-4 sm:grid-cols-2 lg:grid-cols-3">
      {activities.map((activity) => (
        <li key={activity.id}>
          <ActivityCard activity={activity} />
        </li>
      ))}
    </ul>
  );
}
```

`frontend/src/components/activities/CategoryFilter.tsx`:
```tsx
import { FilterLinks } from "@/components/ui/FilterLinks";

import { sameCategory } from "./format";

/** Hàng link lọc category. `active` undefined = đang xem tất cả. */
export function CategoryFilter({ categories, active }: { categories: string[]; active: string | undefined }) {
  return (
    <FilterLinks
      ariaLabel="Filter by category"
      items={[
        { label: "All", href: "/activities", isActive: active === undefined },
        ...categories.map((category) => ({
          label: category,
          href: `/activities?category=${encodeURIComponent(category)}`,
          isActive: active !== undefined && sameCategory(category, active),
        })),
      ]}
    />
  );
}
```

- [ ] **Step 4: Trang danh sách**

`frontend/src/app/activities/page.tsx`:
```tsx
import type { Metadata } from "next";

import { ActivityGrid } from "@/components/activities/ActivityGrid";
import { CategoryFilter } from "@/components/activities/CategoryFilter";
import { parseCategory } from "@/components/activities/format";
import { Container } from "@/components/ui/Container";
import { getActivities, getCategories } from "@/lib/api/activities";

export const metadata: Metadata = { title: "Activities" };

export default async function ActivitiesPage({ searchParams }: PageProps<"/activities">) {
  const category = parseCategory((await searchParams).category);
  const [categories, activities] = await Promise.all([getCategories(), getActivities(category)]);

  return (
    <Container className="space-y-6 py-10">
      <h1 className="font-display text-3xl font-bold sm:text-4xl">Activities</h1>
      <CategoryFilter categories={categories} active={category} />
      <ActivityGrid
        activities={activities}
        emptyMessage={category === undefined ? "No activities yet." : "No activities in this category yet."}
      />
    </Container>
  );
}
```
(`PageProps` là type toàn cục Next 16 tạo ra lúc `next build`, giống `LayoutProps` trong `layout.tsx`.)

- [ ] **Step 5: Menu**

`frontend/src/config/site.ts`, đổi `nav` thành:
```ts
  nav: [
    { label: "Home", href: "/" },
    { label: "Episodes", href: "/episodes" },
    { label: "Activities", href: "/activities" },
  ],
```

- [ ] **Step 6: Lint và build**

Run (trong `frontend/`): `npm run lint` rồi `npm run build`
Expected: lint sạch; build thành công và danh sách route có `ƒ /activities`.

- [ ] **Step 7: Commit**

```bash
git add frontend/src/lib/api/types.ts frontend/src/lib/api/activities.ts frontend/src/components/activities/format.ts frontend/src/components/activities/ActivityCard.tsx frontend/src/components/activities/ActivityGrid.tsx frontend/src/components/activities/CategoryFilter.tsx frontend/src/app/activities/page.tsx frontend/src/config/site.ts
git commit -m "feat(web): add activities page with category filter

Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>"
```

---

### Task 4: Frontend — trang chi tiết `/activities/[slug]`

**Files:**
- Create: `frontend/src/app/activities/[slug]/page.tsx`

**Interfaces:**
- Consumes:
  - `getActivity(slug): Promise<Activity | null>` từ `@/lib/api/activities` (Task 3).
  - Type `Activity`.
  - `Container` và `SmartImage` từ `@/components/ui/*`.

- [ ] **Step 1: Trang chi tiết**

`frontend/src/app/activities/[slug]/page.tsx`:
```tsx
import type { Metadata } from "next";
import Link from "next/link";
import { notFound } from "next/navigation";

import { Container } from "@/components/ui/Container";
import { SmartImage } from "@/components/ui/SmartImage";
import { getActivity } from "@/lib/api/activities";
import type { Activity } from "@/lib/api/types";

type Props = PageProps<"/activities/[slug]">;

export async function generateMetadata({ params }: Props): Promise<Metadata> {
  const activity = await getActivity((await params).slug);
  // Template trong layout.tsx thêm " | Bluekey".
  return activity ? { title: activity.title } : {};
}

export default async function ActivityPage({ params }: Props) {
  const activity = await getActivity((await params).slug);
  if (!activity) notFound();

  return (
    <Container className="py-10">
      <article className="mx-auto max-w-4xl space-y-6">
        <Link href="/activities" className="font-semibold text-brand-blue hover:underline">
          ← All activities
        </Link>
        <header className="space-y-1">
          {activity.category && <p className="font-semibold text-brand-blue">{activity.category}</p>}
          <h1 className="font-display text-3xl font-bold sm:text-4xl">{activity.title}</h1>
        </header>
        <div className="relative aspect-[4/3] overflow-hidden rounded-card bg-brand-cream">
          <SmartImage
            src={activity.preview_url}
            alt={activity.title}
            fill
            sizes="(min-width: 1024px) 896px, 100vw"
            className="object-contain p-4"
            priority
          />
        </div>
        {activity.description && <p className="text-lg leading-relaxed">{activity.description}</p>}
        <DownloadLink activity={activity} />
      </article>
    </Container>
  );
}

/** Có file → nút mở file ở tab mới; không có → "Download coming soon". */
function DownloadLink({ activity }: { activity: Activity }) {
  if (activity.file_url) {
    return (
      <a
        href={activity.file_url}
        target="_blank"
        rel="noopener noreferrer"
        className="inline-block rounded-full bg-brand-orange px-5 py-2 font-display font-semibold text-white transition hover:brightness-110"
      >
        Download ↗
      </a>
    );
  }
  return <p className="rounded-card bg-surface p-4 text-center font-display text-muted">Download coming soon</p>;
}
```

- [ ] **Step 2: Lint và build**

Run (trong `frontend/`): `npm run lint` rồi `npm run build`
Expected: lint sạch; build OK và danh sách route có `ƒ /activities/[slug]`.

- [ ] **Step 3: Commit**

```bash
git add "frontend/src/app/activities/[slug]/page.tsx"
git commit -m "feat(web): add activity detail page with download link

Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>"
```

---

### Task 5: Triển khai và dữ liệu (controller tự làm, có cổng hỏi người dùng)

Task này không giao cho subagent. Bước đánh dấu **HỎI** phải chờ người dùng đồng ý; bước **NGƯỜI DÙNG** do người dùng tự làm.

- [ ] **Step 1 (HỎI): Push backend**, gồm spec, plan và Task 1. Vercel tự build `bluey1-backend`.
- [ ] **Step 2: Kiểm tra API production** (dùng `MSYS_NO_PATHCONV=1`):
  - `/api/activities` trả 200 với 2 activity.
  - `/api/activities/categories` trả `{"data":["Coloring","Wallpaper"]}`.
  - `/api/activities?category=coloring` trả 1 activity.
  - `/api/activities?category=` trả 400.
  - 30 request đồng thời luân phiên các URI trên đều trả 200.
- [ ] **Step 3 (NGƯỜI DÙNG): Sửa dữ liệu trong Supabase SQL Editor.** Đưa người dùng 2 câu SQL:
  ```sql
  -- Backup: lưu kết quả lại (Export/Copy) trước khi chạy UPDATE.
  SELECT * FROM activities WHERE slug IN ('h-nh-n-n-bluey', 't-m-u-gia-nh-heeler');

  UPDATE activities SET slug = 'bluey-wallpaper', title = 'Bluey Wallpaper', preview_url = NULL
  WHERE slug = 'h-nh-n-n-bluey';
  UPDATE activities SET slug = 'heeler-family-colouring', title = 'Heeler Family Colouring', preview_url = NULL
  WHERE slug = 't-m-u-gia-nh-heeler';
  ```
  Kỳ vọng: mỗi câu `UPDATE` báo 1 dòng. Sau đó controller kiểm tra `/api/activities/bluey-wallpaper` và `/api/activities/heeler-family-colouring`: trả 200 và `preview_url` là null.
- [ ] **Step 4 (HỎI): Push frontend**, gồm Task 2–4. Vercel tự build `bluey1-web`.
- [ ] **Step 5: Kiểm tra web production:**
  - `/activities`: có 2 thẻ; "All" có `aria-current`; header có link "Activities".
  - `/activities?category=coloring`: "Coloring" được chọn, chỉ có "Heeler Family Colouring".
  - `/activities?category=%20`: hiện tất cả.
  - `/activities/bluey-wallpaper`: có "Download ↗", `target="_blank"` và tiêu đề tab "Bluey Wallpaper | Bluekey".
  - `/activities/khong-co`: 404.
  - `/episodes` vẫn có `aria-current="page"` trên "All" và nút "Season 1".
  - Rewrite `/api/activities` trả 200.
  - 30 request đồng thời tới `/activities` đều trả 200.
- [ ] **Step 6:** Ghi ledger; báo người dùng kết quả kèm link.
