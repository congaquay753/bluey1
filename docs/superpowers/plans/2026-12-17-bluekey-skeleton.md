# Bluekey — Khung chạy thông suốt: Kế hoạch triển khai

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Dựng khung end-to-end Next.js → Axum (Rust) → Supabase Postgres cho website Bluekey, chạy được trên máy và trên Vercel, với `health` và tính năng mẫu `characters`.

**Architecture:** Backend Axum gom toàn bộ router trong `src/lib.rs` (`build_app`). Hai lớp vỏ mỏng cùng gọi hàm này: `src/main.rs` (server local cổng 8080) và `api/index.rs` (Vercel, runtime Rust chính thức qua `vercel_runtime::axum::VercelLayer`). Mỗi tính năng là một thư mục `src/features/<tên>/` (routes + model + repo). Frontend Next.js 16 gọi backend từ Server Component qua `API_URL`, đồng thời `rewrites` `/api/*` sang backend cho các lời gọi từ trình duyệt về sau.

**Tech Stack:** Rust 2024 edition, axum 0.8, sqlx 0.8 (postgres, rustls), vercel_runtime 2.4 (feature `axum`), tower-http 0.6. Next.js 16.5.1 (App Router, Turbopack), React 19, Tailwind CSS 4 (`@tailwindcss/turbopack`). Supabase Postgres. Test DB: Postgres 16 trong Docker.

**Spec:** `docs/superpowers/specs/2026-12-17-bluekey-skeleton-design.md`

## Global Constraints

- Tên website: **Bluekey**. Ngôn ngữ giao diện: **tiếng Anh**. Giao diện thô, **nền trắng**.
- Không dùng ảnh hay logo chính thức của Bluey. Ảnh lấy qua `image_url` / `public/images/...`.
- Backend: mọi route nằm dưới `/api`. Thành công trả `{"data": ...}`, lỗi trả `{"error":{"code","message"}}` với code ∈ `not_found | bad_request | conflict | internal`.
- Backend: `Config::from_env()` là nơi **duy nhất** đọc biến môi trường. Pool tạo **duy nhất** qua `db::lazy_pool` (bắt buộc `statement_cache_capacity(0)` cho Supabase Transaction Pooler cổng 6543).
- Backend: SQL tường minh + struct có kiểu (`sqlx::FromRow`). Không dùng `row_to_json`, không ghép tên bảng từ input.
- Backend: **mọi query** phải gọi `.persistent(false)` và chạy trong `pool.begin()` … `tx.commit()` (Supabase Transaction Pooler 6543 không dùng được prepared statement có tên, và có thể đổi kết nối giữa Parse/Bind). Khuôn mẫu: `backend/src/features/characters/repo.rs`; test `backend/tests/pooler.rs` (pgbouncer cổng 54330) sẽ bắt lỗi nếu quên.
- CORS: chỉ cho các origin trong `ALLOWED_ORIGINS`. Danh sách rỗng = không cho origin nào. **Không bao giờ dùng `Any`.**
- Test backend **không bao giờ** dùng `DATABASE_URL` (đó là Supabase). Chỉ dùng `TEST_DATABASE_URL`, mặc định `postgres://postgres:postgres@localhost:54329/postgres` (Docker).
- Frontend: biến `API_URL` chỉ dùng phía server, **không** có tiền tố `NEXT_PUBLIC_`. Đọc docs trong `frontend/node_modules/next/dist/docs/` trước khi dùng API Next mà bạn không chắc (Next 16 khác bản cũ, ví dụ `export const dynamic` đã bị bỏ, dùng `await connection()`).
- Tên file ảnh: chữ thường, gạch nối (Vercel phân biệt hoa thường).
- **Không commit** `backend/.env`, `frontend/.env.local`, hay bất kỳ mật khẩu nào. **Không commit** file báo cáo tiếng Việt chưa track ở thư mục gốc, và không đụng tới việc xóa file `h_ng_d_n_phase_1_...md` (người dùng tự quyết).
- Trên Windows, mọi lệnh dưới đây chạy trong **Git Bash** từ thư mục gốc repo `Bluey1/`, trừ khi ghi khác.

---

## File Structure

**Backend (`backend/`)**
| File | Trách nhiệm |
|---|---|
| `Cargo.toml` | crate `bluey1-api`: lib `bluey1_api` + bin `server` (local) + bin `index` (Vercel) |
| `src/lib.rs` | `build_app(state, origins) -> Router`, `unavailable_app(reason) -> Router`, `build_cors` |
| `src/config.rs` | `Config { database_url, allowed_origins }`, `Config::from_env()`, `Config::from_lookup()` |
| `src/db.rs` | `lazy_pool(&str) -> Result<PgPool, sqlx::Error>` |
| `src/state.rs` | `AppState { pool }` |
| `src/error.rs` | `AppError` + `IntoResponse` |
| `src/response.rs` | `DataBody<T>`, `ok(data) -> Json<DataBody<T>>` |
| `src/features/mod.rs` | khai báo các module tính năng |
| `src/features/health.rs` | `GET /api/health` |
| `src/features/characters/{mod,model,repo}.rs` | `GET /api/characters`, `GET /api/characters/{slug}` |
| `src/main.rs` | server local |
| `api/index.rs` | Vercel entry |
| `migrations/0001_baseline.sql`, `0002_content_fields.sql` | schema |
| `seeds/dev.sql` | dữ liệu mẫu (chạy tay) |
| `tests/common/mod.rs` | `empty_db()`, `migrated_db()`, `get_json()` |
| `tests/{health,unavailable,migrations,characters}.rs` | test tích hợp |
| `docker-compose.test.yml` | Postgres test cổng 54329 |
| `vercel.json`, `.vercelignore`, `.env.example` | deploy và cấu hình |

**Frontend (`frontend/`)**
| File | Trách nhiệm |
|---|---|
| `next.config.ts` | Tailwind loader, `images.remotePatterns`, `rewrites` |
| `src/config/site.ts` | tên, mô tả, logo, menu |
| `src/app/globals.css` | design token (`@theme`) |
| `src/app/layout.tsx` | font, Header, Footer, metadata |
| `src/app/page.tsx` | banner + lưới nhân vật |
| `src/app/error.tsx`, `src/app/not-found.tsx` | trang lỗi |
| `src/components/layout/{Header,Footer}.tsx` | khung trang |
| `src/components/ui/{Container,Card,Button,SectionTitle,SmartImage}.tsx` | UI dùng chung |
| `src/components/characters/{CharacterCard,CharacterGrid}.tsx` | UI tính năng characters |
| `src/lib/api/types.ts` | `ApiData<T>`, `ApiErrorBody`, `Character` |
| `src/lib/api/server.ts` | `ApiError`, `apiGet<T>(path)` (chỉ server) |
| `src/lib/api/characters.ts` | `getCharacters()` |
| `public/images/...` | logo, banner, ảnh nhân vật, placeholder |
| `.env.example` | mẫu `API_URL` |

---

### Task 0: Chuẩn bị môi trường và dọn repo

**Files:**
- Modify: `.gitignore` (viết lại, bỏ BOM)
- Snapshot (commit nguyên trạng): bản nháp `backend/` hiện có

**Interfaces:**
- Consumes: không có
- Produces: repo sạch, `cargo`/`sqlx`/`docker` chạy được trong Git Bash

- [ ] **Step 1: Đưa Rust vào PATH của Git Bash và kiểm tra công cụ**

Rust đã cài ở `~/.cargo/bin` nhưng chưa có trong PATH của Git Bash.

```bash
grep -q 'cargo/bin' ~/.bashrc 2>/dev/null || echo 'export PATH="$HOME/.cargo/bin:$PATH"' >> ~/.bashrc
export PATH="$HOME/.cargo/bin:$PATH"
cargo --version && sqlx --version && docker --version && node --version
```

Expected: in ra 4 phiên bản (cargo 1.100+, sqlx-cli, Docker 29+, Node 24). Nếu `docker info` báo không kết nối được daemon thì mở Docker Desktop và chờ nó chạy xong.

- [ ] **Step 2: Lưu lại bản nháp backend hiện có thành một commit riêng**

Để có thể xem lại hoặc khôi phục code nháp sau khi tái cấu trúc. `backend/.env` đã bị `.gitignore` chặn, kiểm tra lại trước khi add:

```bash
git check-ignore backend/.env && echo "OK: .env ignored"
git add backend/Cargo.toml backend/Cargo.lock backend/vercel.json backend/api backend/src backend/.gitkeep
git status --short backend
```

Expected: dòng `OK: .env ignored`, và `git status` **không** liệt kê `backend/.env`.

```bash
git commit -m "chore: snapshot backend draft before restructure"
```

- [ ] **Step 3: Viết lại `.gitignore` gốc (bỏ ký tự BOM, cho phép `.env.example`)**

Ghi đè toàn bộ file bằng nội dung sau (UTF-8 **không BOM**, dùng Write tool hoặc editor):

```gitignore
secrets-local.txt
*.secret.txt
.env
.env.*
!.env.example
backend/target/

1.txt
```

Thêm dòng sau vào **cuối** `frontend/.gitignore` (file này đang có `.env*`):

```gitignore
!.env.example
```

- [ ] **Step 4: Kiểm tra quy tắc ignore**

```bash
head -c 3 .gitignore | od -c | head -1
git check-ignore -q backend/.env && echo "backend/.env ignored"
git check-ignore -q frontend/.env.local && echo "frontend/.env.local ignored"
git check-ignore -q backend/.env.example || echo "backend/.env.example NOT ignored"
git check-ignore -q frontend/.env.example || echo "frontend/.env.example NOT ignored"
```

Expected: dòng `od` bắt đầu bằng `s   e   c` (không còn `357 273 277`), và đủ 4 dòng thông báo.

- [ ] **Step 5: Commit**

```bash
git add .gitignore frontend/.gitignore
git commit -m "chore: fix gitignore BOM and allow .env.example"
```

---

### Task 1: Khung crate backend và `Config`

**Files:**
- Delete: `backend/src/lib/api.ts`, `backend/.gitkeep`, `backend/src/main.rs`, `backend/api/index.rs`, `backend/vercel.json`, `backend/Cargo.lock`
- Replace: `backend/Cargo.toml`, `backend/src/lib.rs`
- Create: `backend/src/config.rs`

**Interfaces:**
- Consumes: không có
- Produces:
  - `bluey1_api::config::Config { pub database_url: String, pub allowed_origins: Vec<String> }`
  - `Config::from_env() -> Result<Config, ConfigError>`
  - `Config::from_lookup(impl Fn(&str) -> Option<String>) -> Result<Config, ConfigError>`
  - `ConfigError::Missing(&'static str)` (Display: `missing environment variable DATABASE_URL`)

- [ ] **Step 1: Xóa các file nháp sẽ được thay thế**

`api.ts` là code TypeScript đặt nhầm chỗ; phần tương đương sẽ được viết lại ở Task 8. `main.rs`, `api/index.rs`, `vercel.json` sẽ được viết lại ở Task 3–4.

```bash
git rm -q backend/src/lib/api.ts backend/.gitkeep backend/src/main.rs backend/api/index.rs backend/vercel.json backend/Cargo.lock
```

- [ ] **Step 2: Ghi `backend/Cargo.toml` (chưa có `[[bin]]`, sẽ thêm ở Task 3–4)**

```toml
[package]
name = "bluey1-api"
version = "0.1.0"
edition = "2024"

[lib]
name = "bluey1_api"
path = "src/lib.rs"

[dependencies]
axum = "0.8"
tokio = { version = "1", features = ["full"] }
sqlx = { version = "0.8", default-features = false, features = ["runtime-tokio", "tls-rustls", "postgres", "macros", "migrate", "uuid", "chrono"] }
serde = { version = "1", features = ["derive"] }
serde_json = "1"
uuid = { version = "1", features = ["serde"] }
chrono = { version = "0.4", features = ["serde"] }
thiserror = "2"
tower = "0.5"
tower-http = { version = "0.6", features = ["cors"] }
tracing = "0.1"
tracing-subscriber = { version = "0.3", features = ["env-filter"] }
dotenvy = "0.15"
vercel_runtime = { version = "2.4", features = ["axum"] }

[dev-dependencies]
http-body-util = "0.1"
uuid = { version = "1", features = ["v4"] }

[profile.release]
codegen-units = 1
lto = "fat"
opt-level = 3
```

Lưu ý: `tls-rustls` là bắt buộc vì Supabase yêu cầu SSL (bản nháp cũ thiếu feature này).

- [ ] **Step 3: Ghi `backend/src/lib.rs` tạm thời**

```rust
pub mod config;
```

- [ ] **Step 4: Viết test cho `Config` trước, với phần thân hàm chưa làm**

Ghi `backend/src/config.rs`:

```rust
use std::env;

#[derive(Debug, Clone)]
pub struct Config {
    pub database_url: String,
    pub allowed_origins: Vec<String>,
}

#[derive(Debug, thiserror::Error, PartialEq)]
pub enum ConfigError {
    #[error("missing environment variable {0}")]
    Missing(&'static str),
}

impl Config {
    pub fn from_env() -> Result<Self, ConfigError> {
        Self::from_lookup(|key| env::var(key).ok())
    }

    pub fn from_lookup(_lookup: impl Fn(&str) -> Option<String>) -> Result<Self, ConfigError> {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    fn lookup_from(pairs: &[(&str, &str)]) -> impl Fn(&str) -> Option<String> {
        let map: HashMap<String, String> = pairs
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect();
        move |key| map.get(key).cloned()
    }

    #[test]
    fn missing_database_url_is_an_error() {
        let result = Config::from_lookup(lookup_from(&[]));
        assert_eq!(result.unwrap_err(), ConfigError::Missing("DATABASE_URL"));
    }

    #[test]
    fn parses_comma_separated_origins() {
        let cfg = Config::from_lookup(lookup_from(&[
            ("DATABASE_URL", "postgres://x"),
            ("ALLOWED_ORIGINS", " https://a.app , ,https://b.app"),
        ]))
        .unwrap();
        assert_eq!(cfg.allowed_origins, vec!["https://a.app", "https://b.app"]);
    }
}
```

- [ ] **Step 5: Chạy test, xác nhận FAIL**

```bash
cd backend && cargo test --lib config; cd ..
```

Expected: biên dịch được (lần đầu tải crate mất 1–3 phút), 2 test FAIL với `not yet implemented`.

- [ ] **Step 6: Viết phần cài đặt — ghi đè toàn bộ `backend/src/config.rs`**

```rust
use std::env;

#[derive(Debug, Clone)]
pub struct Config {
    pub database_url: String,
    pub allowed_origins: Vec<String>,
}

#[derive(Debug, thiserror::Error, PartialEq)]
pub enum ConfigError {
    #[error("missing environment variable {0}")]
    Missing(&'static str),
}

impl Config {
    /// Đọc cấu hình từ biến môi trường. Đây là nơi DUY NHẤT đọc env.
    pub fn from_env() -> Result<Self, ConfigError> {
        Self::from_lookup(|key| env::var(key).ok())
    }

    /// Tách riêng để test được mà không đụng biến môi trường thật.
    pub fn from_lookup(lookup: impl Fn(&str) -> Option<String>) -> Result<Self, ConfigError> {
        let database_url = lookup("DATABASE_URL")
            .filter(|v| !v.trim().is_empty())
            .ok_or(ConfigError::Missing("DATABASE_URL"))?;

        let allowed_origins = lookup("ALLOWED_ORIGINS")
            .unwrap_or_default()
            .split(',')
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(String::from)
            .collect();

        Ok(Self {
            database_url,
            allowed_origins,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    fn lookup_from(pairs: &[(&str, &str)]) -> impl Fn(&str) -> Option<String> {
        let map: HashMap<String, String> = pairs
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect();
        move |key| map.get(key).cloned()
    }

    #[test]
    fn missing_database_url_is_an_error() {
        let result = Config::from_lookup(lookup_from(&[]));
        assert_eq!(result.unwrap_err(), ConfigError::Missing("DATABASE_URL"));
    }

    #[test]
    fn parses_comma_separated_origins() {
        let cfg = Config::from_lookup(lookup_from(&[
            ("DATABASE_URL", "postgres://x"),
            ("ALLOWED_ORIGINS", " https://a.app , ,https://b.app"),
        ]))
        .unwrap();
        assert_eq!(cfg.allowed_origins, vec!["https://a.app", "https://b.app"]);
    }
}
```

- [ ] **Step 7: Chạy test, xác nhận PASS**

```bash
cd backend && cargo test --lib config && cargo fmt --check; cd ..
```

Expected: `test result: ok. 2 passed`, `cargo fmt --check` không in gì.

- [ ] **Step 8: Commit**

```bash
git add backend/Cargo.toml backend/Cargo.lock backend/src/lib.rs backend/src/config.rs
git commit -m "feat(api): restructure crate and add Config"
```

---

### Task 2: Postgres test trong Docker và migration

**Files:**
- Create: `backend/docker-compose.test.yml`, `backend/tests/common/mod.rs`, `backend/tests/migrations.rs`, `backend/migrations/0001_baseline.sql`, `backend/migrations/0002_content_fields.sql`, `backend/seeds/dev.sql`

**Interfaces:**
- Consumes: không có
- Produces:
  - `tests/common::empty_db() -> PgPool` (database mới, chưa migrate)
  - `tests/common::migrated_db() -> PgPool` (đã chạy `./migrations`)
  - Sau migration: `characters/episodes/activities` có `slug text NOT NULL UNIQUE`, `sort_order int NOT NULL DEFAULT 0`, `is_published bool NOT NULL DEFAULT true`, `updated_at timestamptz` (tự cập nhật bằng trigger); SQL function `slugify(text)`; `favorites` có `UNIQUE(user_key,item_type,item_id)` và `CHECK item_type IN ('character','episode','activity')`; RLS bật trên 5 bảng và `_sqlx_migrations`.

- [ ] **Step 1: Ghi `backend/docker-compose.test.yml` và bật Postgres test**

```yaml
# Postgres chỉ dùng cho test local (cargo test). Không liên quan Supabase.
services:
  test-db:
    image: postgres:16-alpine
    environment:
      POSTGRES_USER: postgres
      POSTGRES_PASSWORD: postgres
      POSTGRES_DB: postgres
    ports:
      - "54329:5432"
```

```bash
cd backend && docker compose -f docker-compose.test.yml up -d --wait; cd ..
```

Expected: `Container ...-test-db-1  Healthy`.

- [ ] **Step 2: Ghi helper test `backend/tests/common/mod.rs` (phiên bản chưa có `get_json`, Task 3 sẽ bổ sung)**

```rust
//! Tiện ích dùng chung cho test tích hợp.
//!
//! Test KHÔNG BAO GIỜ dùng DATABASE_URL (đó là Supabase). Chỉ dùng TEST_DATABASE_URL,
//! mặc định là Postgres trong Docker: `docker compose -f docker-compose.test.yml up -d`.
#![allow(dead_code)] // mỗi file test chỉ dùng một phần helper

use sqlx::{Connection, PgConnection, PgPool};

const DEFAULT_TEST_DATABASE_URL: &str = "postgres://postgres:postgres@localhost:54329/postgres";

fn admin_url() -> String {
    std::env::var("TEST_DATABASE_URL").unwrap_or_else(|_| DEFAULT_TEST_DATABASE_URL.to_string())
}

/// Tạo một database mới tinh (tên ngẫu nhiên), chưa chạy migration.
pub async fn empty_db() -> PgPool {
    let admin_url = admin_url();
    let name = format!("test_{}", uuid::Uuid::new_v4().simple());

    let mut admin = PgConnection::connect(&admin_url).await.unwrap_or_else(|e| {
        panic!("Cannot connect to test Postgres at {admin_url}: {e}. Did you run docker compose -f docker-compose.test.yml up -d?")
    });
    sqlx::query(&format!("CREATE DATABASE {name}"))
        .execute(&mut admin)
        .await
        .unwrap();

    let (base, _) = admin_url.rsplit_once('/').unwrap();
    PgPool::connect(&format!("{base}/{name}")).await.unwrap()
}

/// Database mới đã chạy đủ migration.
pub async fn migrated_db() -> PgPool {
    let pool = empty_db().await;
    sqlx::migrate!("./migrations").run(&pool).await.unwrap();
    pool
}
```

- [ ] **Step 3: Viết test migration trước — `backend/tests/migrations.rs`**

Test mô phỏng đúng DB Supabase hiện tại: chạy baseline, chèn dữ liệu kiểu cũ (không có slug, có favorite trùng), rồi chạy `0002` **hai lần**.

```rust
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
```

- [ ] **Step 4: Chạy test, xác nhận FAIL**

```bash
cd backend && cargo test --test migrations; cd ..
```

Expected: lỗi biên dịch `couldn't read ...migrations/0001_baseline.sql` (file chưa tồn tại).

- [ ] **Step 5: Ghi `backend/migrations/0001_baseline.sql` (đúng cấu trúc bảng hiện có trên Supabase)**

```sql
-- Baseline: đúng cấu trúc 5 bảng đã tạo bằng tay trên Supabase (2026-12).
-- IF NOT EXISTS: chạy trên DB Supabase hiện có thì không đổi gì; trên DB mới thì dựng đủ bảng.

CREATE TABLE IF NOT EXISTS characters (
    id          uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    name        text NOT NULL,
    role        text,
    bio         text,
    image_url   text,
    created_at  timestamptz NOT NULL DEFAULT now()
);

CREATE TABLE IF NOT EXISTS episodes (
    id              uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    title           text NOT NULL,
    season          integer NOT NULL DEFAULT 1,
    episode_number  integer,
    description     text,
    video_url       text,
    thumbnail_url   text,
    created_at      timestamptz NOT NULL DEFAULT now()
);

CREATE TABLE IF NOT EXISTS activities (
    id           uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    title        text NOT NULL,
    category     text,
    description  text,
    file_url     text,
    preview_url  text,
    created_at   timestamptz NOT NULL DEFAULT now()
);

CREATE TABLE IF NOT EXISTS favorites (
    id          uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    user_key    text NOT NULL,
    item_type   text NOT NULL,
    item_id     uuid NOT NULL,
    created_at  timestamptz NOT NULL DEFAULT now()
);

CREATE TABLE IF NOT EXISTS feedbacks (
    id           uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    sender_name  text NOT NULL,
    email        text,
    message      text NOT NULL,
    created_at   timestamptz NOT NULL DEFAULT now()
);
```

- [ ] **Step 6: Ghi `backend/migrations/0002_content_fields.sql`**

```sql
-- Thêm các cột giúp sửa nội dung linh hoạt + ràng buộc + bật RLS.
-- Viết idempotent để chạy lại an toàn.

-- 1) Hàm tạo slug: chữ thường, ký tự lạ -> '-', bỏ '-' ở hai đầu.
CREATE OR REPLACE FUNCTION slugify(input text) RETURNS text
LANGUAGE sql IMMUTABLE AS $$
    SELECT trim(both '-' from regexp_replace(lower(coalesce(input, '')), '[^a-z0-9]+', '-', 'g'))
$$;

-- 2) Trigger tự cập nhật updated_at khi UPDATE.
CREATE OR REPLACE FUNCTION set_updated_at() RETURNS trigger
LANGUAGE plpgsql AS $$
BEGIN
    NEW.updated_at := now();
    RETURN NEW;
END;
$$;

-- 3) Cột nội dung cho 3 bảng characters / episodes / activities.
DO $$
DECLARE
    t text;
    src text;
BEGIN
    FOREACH t IN ARRAY ARRAY['characters', 'episodes', 'activities'] LOOP
        src := CASE t WHEN 'characters' THEN 'name' ELSE 'title' END;

        EXECUTE format('ALTER TABLE %I ADD COLUMN IF NOT EXISTS slug text', t);
        EXECUTE format('ALTER TABLE %I ADD COLUMN IF NOT EXISTS sort_order integer NOT NULL DEFAULT 0', t);
        EXECUTE format('ALTER TABLE %I ADD COLUMN IF NOT EXISTS is_published boolean NOT NULL DEFAULT true', t);
        EXECUTE format('ALTER TABLE %I ADD COLUMN IF NOT EXISTS updated_at timestamptz NOT NULL DEFAULT now()', t);

        -- Điền slug cho bản ghi cũ; trùng thì thêm hậu tố -2, -3...; rỗng thì dùng 'item'.
        EXECUTE format($f$
            WITH base AS (
                SELECT id,
                       coalesce(nullif(slugify(%2$I), ''), 'item') AS s,
                       row_number() OVER (
                           PARTITION BY coalesce(nullif(slugify(%2$I), ''), 'item')
                           ORDER BY created_at, id
                       ) AS n
                FROM %1$I
                WHERE slug IS NULL
            )
            UPDATE %1$I AS t
            SET slug = CASE WHEN base.n = 1 THEN base.s ELSE base.s || '-' || base.n END
            FROM base
            WHERE t.id = base.id
        $f$, t, src);

        EXECUTE format('ALTER TABLE %I ALTER COLUMN slug SET NOT NULL', t);

        IF NOT EXISTS (SELECT 1 FROM pg_constraint WHERE conname = t || '_slug_key') THEN
            EXECUTE format('ALTER TABLE %I ADD CONSTRAINT %I UNIQUE (slug)', t, t || '_slug_key');
        END IF;

        EXECUTE format('DROP TRIGGER IF EXISTS %I ON %I', t || '_set_updated_at', t);
        EXECUTE format(
            'CREATE TRIGGER %I BEFORE UPDATE ON %I FOR EACH ROW EXECUTE FUNCTION set_updated_at()',
            t || '_set_updated_at', t
        );
    END LOOP;
END $$;

-- 4) favorites: bỏ bản ghi trùng (giữ bản cũ nhất), rồi thêm UNIQUE + CHECK.
DELETE FROM favorites f
USING favorites g
WHERE f.user_key = g.user_key
  AND f.item_type = g.item_type
  AND f.item_id = g.item_id
  AND (f.created_at, f.id) > (g.created_at, g.id);

DO $$
BEGIN
    IF NOT EXISTS (SELECT 1 FROM pg_constraint WHERE conname = 'favorites_user_item_key') THEN
        ALTER TABLE favorites
            ADD CONSTRAINT favorites_user_item_key UNIQUE (user_key, item_type, item_id);
    END IF;
    IF NOT EXISTS (SELECT 1 FROM pg_constraint WHERE conname = 'favorites_item_type_check') THEN
        ALTER TABLE favorites
            ADD CONSTRAINT favorites_item_type_check
            CHECK (item_type IN ('character', 'episode', 'activity'));
    END IF;
END $$;

-- 5) Bật RLS, KHÔNG tạo policy: anon key của Supabase không đọc/ghi được.
--    Backend kết nối bằng role postgres (owner) nên không bị ảnh hưởng.
ALTER TABLE characters ENABLE ROW LEVEL SECURITY;
ALTER TABLE episodes   ENABLE ROW LEVEL SECURITY;
ALTER TABLE activities ENABLE ROW LEVEL SECURITY;
ALTER TABLE favorites  ENABLE ROW LEVEL SECURITY;
ALTER TABLE feedbacks  ENABLE ROW LEVEL SECURITY;

-- Bảng theo dõi migration của sqlx cũng nằm trong schema public -> khóa luôn.
DO $$
BEGIN
    IF to_regclass('public._sqlx_migrations') IS NOT NULL THEN
        ALTER TABLE public._sqlx_migrations ENABLE ROW LEVEL SECURITY;
    END IF;
END $$;
```

- [ ] **Step 7: Chạy test, xác nhận PASS**

```bash
cd backend && cargo test --test migrations; cd ..
```

Expected: `test content_fields_backfills_legacy_rows_and_is_rerunnable ... ok`.

- [ ] **Step 8: Ghi dữ liệu mẫu `backend/seeds/dev.sql`**

```sql
-- Dữ liệu mẫu cho DB local/dev. Chạy bằng tay SAU khi migrate:
--   psql "$DATABASE_URL" -f seeds/dev.sql   (hoặc dán vào Supabase SQL Editor)
-- Idempotent: ON CONFLICT (slug) DO NOTHING.
INSERT INTO characters (slug, name, role, bio, image_url, sort_order) VALUES
    ('character-1', 'Character One', 'Big sister', 'Loves games and making up new ones.', '/images/characters/character-1.png', 1),
    ('character-2', 'Character Two', 'Little sister', 'Small, brave and full of ideas.', NULL, 2),
    ('character-3', 'Character Three', 'Dad', 'Always ready to play along.', NULL, 3)
ON CONFLICT (slug) DO NOTHING;
```

- [ ] **Step 9: Commit**

```bash
git add backend/docker-compose.test.yml backend/tests backend/migrations backend/seeds
git commit -m "feat(api): add baseline and content-fields migrations with tests"
```

---

### Task 3: Lõi API (`AppError`, `build_app`, `/api/health`) và server local

**Files:**
- Create: `backend/src/state.rs`, `backend/src/error.rs`, `backend/src/response.rs`, `backend/src/db.rs`, `backend/src/features/mod.rs`, `backend/src/features/health.rs`, `backend/src/main.rs`, `backend/.env.example`, `backend/tests/health.rs`, `backend/tests/unavailable.rs`
- Modify: `backend/src/lib.rs`, `backend/Cargo.toml` (thêm `[[bin]] server`), `backend/tests/common/mod.rs` (thêm `get_json`)

**Interfaces:**
- Consumes: `Config` (Task 1); `migrated_db()` (Task 2)
- Produces:
  - `bluey1_api::state::AppState { pub pool: PgPool }` (`Clone`)
  - `bluey1_api::error::AppError::{NotFound, BadRequest(String), Conflict(String), Internal(String)}` + `From<sqlx::Error>`
  - `bluey1_api::response::ok<T: Serialize>(T) -> Json<DataBody<T>>`
  - `bluey1_api::db::lazy_pool(&str) -> Result<PgPool, sqlx::Error>`
  - `bluey1_api::build_app(AppState, &[String]) -> Router`
  - `bluey1_api::unavailable_app(String) -> Router`
  - `bluey1_api::build_cors(&[String]) -> CorsLayer`
  - `tests/common::get_json(PgPool, &str) -> (StatusCode, serde_json::Value)`
  - Mỗi tính năng có `pub fn routes() -> Router<AppState>` với path **không** gồm tiền tố `/api` (được `nest` trong `build_app`).

- [ ] **Step 1: Bổ sung `get_json` — ghi đè toàn bộ `backend/tests/common/mod.rs`**

```rust
//! Tiện ích dùng chung cho test tích hợp.
//!
//! Test KHÔNG BAO GIỜ dùng DATABASE_URL (đó là Supabase). Chỉ dùng TEST_DATABASE_URL,
//! mặc định là Postgres trong Docker: `docker compose -f docker-compose.test.yml up -d`.
#![allow(dead_code)] // mỗi file test chỉ dùng một phần helper

use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use bluey1_api::{build_app, state::AppState};
use http_body_util::BodyExt;
use serde_json::Value;
use sqlx::{Connection, PgConnection, PgPool};
use tower::ServiceExt;

const DEFAULT_TEST_DATABASE_URL: &str = "postgres://postgres:postgres@localhost:54329/postgres";

fn admin_url() -> String {
    std::env::var("TEST_DATABASE_URL").unwrap_or_else(|_| DEFAULT_TEST_DATABASE_URL.to_string())
}

/// Tạo một database mới tinh (tên ngẫu nhiên), chưa chạy migration.
pub async fn empty_db() -> PgPool {
    let admin_url = admin_url();
    let name = format!("test_{}", uuid::Uuid::new_v4().simple());

    let mut admin = PgConnection::connect(&admin_url).await.unwrap_or_else(|e| {
        panic!("Cannot connect to test Postgres at {admin_url}: {e}. Did you run docker compose -f docker-compose.test.yml up -d?")
    });
    sqlx::query(&format!("CREATE DATABASE {name}"))
        .execute(&mut admin)
        .await
        .unwrap();

    let (base, _) = admin_url.rsplit_once('/').unwrap();
    PgPool::connect(&format!("{base}/{name}")).await.unwrap()
}

/// Database mới đã chạy đủ migration.
pub async fn migrated_db() -> PgPool {
    let pool = empty_db().await;
    sqlx::migrate!("./migrations").run(&pool).await.unwrap();
    pool
}

/// Gửi GET tới router (không cần mở cổng mạng), trả về (status, JSON body).
pub async fn get_json(pool: PgPool, uri: &str) -> (StatusCode, Value) {
    let app = build_app(AppState { pool }, &[]);
    let response = app
        .oneshot(Request::builder().uri(uri).body(Body::empty()).unwrap())
        .await
        .unwrap();
    let status = response.status();
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    let json = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
    (status, json)
}
```

- [ ] **Step 2: Viết test trước — `backend/tests/health.rs`**

```rust
mod common;

use axum::http::StatusCode;
use serde_json::json;

#[tokio::test]
async fn health_reports_ok_when_db_reachable() {
    let pool = common::migrated_db().await;
    let (status, body) = common::get_json(pool, "/api/health").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body, json!({ "status": "ok", "db": "connected" }));
}

#[tokio::test]
async fn unknown_route_returns_json_404() {
    let pool = common::migrated_db().await;
    let (status, body) = common::get_json(pool, "/api/does-not-exist").await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(body["error"]["code"], "not_found");
}
```

- [ ] **Step 3: Viết test trước — `backend/tests/unavailable.rs`**

```rust
use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use bluey1_api::unavailable_app;
use http_body_util::BodyExt;
use serde_json::{Value, json};
use tower::ServiceExt;

#[tokio::test]
async fn unavailable_app_returns_503_json_for_any_path() {
    let app = unavailable_app("missing environment variable DATABASE_URL".into());
    let response = app
        .oneshot(
            Request::builder()
                .uri("/api/health")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::SERVICE_UNAVAILABLE);
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    let body: Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(
        body,
        json!({ "status": "error", "reason": "missing environment variable DATABASE_URL" })
    );
}
```

- [ ] **Step 4: Chạy test, xác nhận FAIL**

```bash
cd backend && cargo test --test health --test unavailable; cd ..
```

Expected: lỗi biên dịch `unresolved imports bluey1_api::build_app, bluey1_api::state, bluey1_api::unavailable_app`.

- [ ] **Step 5: Ghi `backend/src/state.rs`**

```rust
use sqlx::PgPool;

/// Dữ liệu dùng chung cho mọi handler. Thêm field mới ở đây khi cần (vd: storage client).
#[derive(Clone)]
pub struct AppState {
    pub pool: PgPool,
}
```

- [ ] **Step 6: Ghi `backend/src/error.rs`**

```rust
use axum::{
    Json,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde_json::json;

/// Lỗi chung của API. Handler trả `Result<_, AppError>`.
#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error("not found")]
    NotFound,
    #[error("{0}")]
    BadRequest(String),
    #[error("{0}")]
    Conflict(String),
    #[error("internal error: {0}")]
    Internal(String),
}

impl From<sqlx::Error> for AppError {
    fn from(err: sqlx::Error) -> Self {
        AppError::Internal(err.to_string())
    }
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, code, message) = match &self {
            AppError::NotFound => (
                StatusCode::NOT_FOUND,
                "not_found",
                "Resource not found".to_string(),
            ),
            AppError::BadRequest(m) => (StatusCode::BAD_REQUEST, "bad_request", m.clone()),
            AppError::Conflict(m) => (StatusCode::CONFLICT, "conflict", m.clone()),
            AppError::Internal(detail) => {
                // Chi tiết chỉ ghi log, không trả cho client.
                tracing::error!(%detail, "internal error");
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "internal",
                    "Something went wrong".to_string(),
                )
            }
        };

        (
            status,
            Json(json!({ "error": { "code": code, "message": message } })),
        )
            .into_response()
    }
}
```

- [ ] **Step 7: Ghi `backend/src/response.rs`**

```rust
use axum::Json;
use serde::Serialize;

/// Vỏ chuẩn cho phản hồi thành công: `{ "data": ... }`.
/// Sau này có thể thêm `meta` (phân trang) mà không phá FE.
#[derive(Debug, Serialize)]
pub struct DataBody<T> {
    pub data: T,
}

pub fn ok<T: Serialize>(data: T) -> Json<DataBody<T>> {
    Json(DataBody { data })
}
```

- [ ] **Step 8: Ghi `backend/src/db.rs`**

```rust
use std::{str::FromStr, time::Duration};

use sqlx::{
    PgPool,
    postgres::{PgConnectOptions, PgPoolOptions},
};

/// Tạo pool kết nối "lười": chưa mở kết nối nào cho tới khi có query đầu tiên.
/// Chỉ lỗi khi DATABASE_URL sai cú pháp.
///
/// - `statement_cache_capacity(0)`: bắt buộc với Supabase Transaction Pooler (cổng 6543).
/// - `max_connections` nhỏ: phù hợp serverless.
pub fn lazy_pool(database_url: &str) -> Result<PgPool, sqlx::Error> {
    let options = PgConnectOptions::from_str(database_url)?.statement_cache_capacity(0);

    Ok(PgPoolOptions::new()
        .max_connections(3)
        .acquire_timeout(Duration::from_secs(5))
        .connect_lazy_with(options))
}
```

- [ ] **Step 9: Ghi `backend/src/features/health.rs`**

```rust
use axum::{Json, Router, extract::State, http::StatusCode, routing::get};
use serde_json::{Value, json};

use crate::state::AppState;

pub fn routes() -> Router<AppState> {
    Router::new().route("/health", get(health))
}

async fn health(State(state): State<AppState>) -> (StatusCode, Json<Value>) {
    match sqlx::query_scalar::<_, i32>("SELECT 1")
        .fetch_one(&state.pool)
        .await
    {
        Ok(_) => (
            StatusCode::OK,
            Json(json!({ "status": "ok", "db": "connected" })),
        ),
        Err(err) => {
            tracing::error!(error = %err, "health check: database unreachable");
            (
                StatusCode::SERVICE_UNAVAILABLE,
                Json(json!({ "status": "error", "reason": "database unreachable" })),
            )
        }
    }
}
```

- [ ] **Step 10: Ghi `backend/src/features/mod.rs` (chỉ có health ở bước này)**

```rust
pub mod health;
```

- [ ] **Step 11: Ghi `backend/src/lib.rs` (chỉ merge health ở bước này)**

```rust
pub mod config;
pub mod db;
pub mod error;
pub mod features;
pub mod response;
pub mod state;

use axum::http::{HeaderValue, Method, header};
use axum::{Json, Router, http::StatusCode, response::IntoResponse};
use serde_json::json;
use tower_http::cors::{AllowOrigin, CorsLayer};

use crate::error::AppError;
use crate::state::AppState;

/// Router đầy đủ của API. main.rs (local) và api/index.rs (Vercel) cùng gọi hàm này.
pub fn build_app(state: AppState, allowed_origins: &[String]) -> Router {
    let api = Router::new().merge(features::health::routes());

    Router::new()
        .nest("/api", api)
        .fallback(not_found)
        .layer(build_cors(allowed_origins))
        .with_state(state)
}

/// Router dự phòng khi không đọc được cấu hình: mọi request trả 503 JSON.
pub fn unavailable_app(reason: String) -> Router {
    Router::new().fallback(move || {
        let reason = reason.clone();
        async move {
            (
                StatusCode::SERVICE_UNAVAILABLE,
                Json(json!({ "status": "error", "reason": reason })),
            )
        }
    })
}

async fn not_found() -> impl IntoResponse {
    AppError::NotFound
}

/// CORS chặt: chỉ cho phép đúng các origin trong danh sách. Danh sách rỗng = không cho origin nào.
pub fn build_cors(allowed_origins: &[String]) -> CorsLayer {
    let origins: Vec<HeaderValue> = allowed_origins
        .iter()
        .filter_map(|o| HeaderValue::from_str(o).ok())
        .collect();

    CorsLayer::new()
        .allow_origin(AllowOrigin::list(origins))
        .allow_methods([Method::GET, Method::POST, Method::DELETE])
        .allow_headers([header::CONTENT_TYPE])
}
```

- [ ] **Step 12: Chạy test, xác nhận PASS**

```bash
cd backend && cargo test; cd ..
```

Expected: tất cả PASS — `config` 2, `health` 2, `migrations` 1, `unavailable` 1.

- [ ] **Step 13: Thêm server local — ghi `backend/src/main.rs`**

```rust
//! Entry chạy trên máy: `cargo run --bin server` (cổng PORT, mặc định 8080).
use std::{env, net::SocketAddr};

use bluey1_api::{build_app, config::Config, db, state::AppState};
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()))
        .init();

    let config =
        Config::from_env().unwrap_or_else(|e| panic!("Config error: {e}. Check backend/.env"));
    let pool =
        db::lazy_pool(&config.database_url).expect("DATABASE_URL is not a valid Postgres URL");

    // Thử kết nối ngay để báo lỗi sớm khi chạy local.
    sqlx::query("SELECT 1")
        .execute(&pool)
        .await
        .expect("Cannot reach the database. Check DATABASE_URL in backend/.env");

    let app = build_app(AppState { pool }, &config.allowed_origins);

    let port: u16 = env::var("PORT")
        .ok()
        .and_then(|p| p.parse().ok())
        .unwrap_or(8080);
    let addr = SocketAddr::from(([127, 0, 0, 1], port));
    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .expect("Cannot bind port");
    tracing::info!("API listening on http://{addr}");
    axum::serve(listener, app).await.expect("Server error");
}
```

Thêm vào `backend/Cargo.toml`, ngay **sau** khối `[lib]`:

```toml
# Chạy trên máy: cargo run --bin server
[[bin]]
name = "server"
path = "src/main.rs"
```

- [ ] **Step 14: Ghi `backend/.env.example`**

```dotenv
# Chép thành backend/.env rồi điền giá trị thật. KHÔNG commit file .env.
# Supabase -> Connect -> Transaction pooler (cổng 6543)
DATABASE_URL=postgresql://postgres.<project-ref>:<password>@aws-0-<region>.pooler.supabase.com:6543/postgres?sslmode=require
# Các origin được phép gọi trực tiếp (cách nhau dấu phẩy). Để trống = không cho origin nào.
ALLOWED_ORIGINS=http://localhost:3000
# Mức log: error | warn | info | debug
RUST_LOG=info
```

Mở `backend/.env` (đã có, không commit) và bảo đảm có `DATABASE_URL` trỏ tới **Transaction pooler cổng 6543** của Supabase. Không in nội dung file này ra log.

- [ ] **Step 15: Chạy server local với Supabase và kiểm tra**

```bash
cd backend && cargo run --bin server
```

Ở terminal khác:

```bash
curl -s localhost:8080/api/health; echo
curl -s localhost:8080/api/nope; echo
```

Expected:
```
{"db":"connected","status":"ok"}
{"error":{"code":"not_found","message":"Resource not found"}}
```

Dừng server bằng Ctrl+C. Nếu server panic với `Cannot reach the database`, kiểm tra lại `DATABASE_URL` (mật khẩu, cổng 6543, `sslmode=require`).

- [ ] **Step 16: Lint và commit**

```bash
cd backend && cargo clippy --all-targets -- -D warnings && cargo fmt --check; cd ..
git add backend/Cargo.toml backend/Cargo.lock backend/src backend/tests backend/.env.example
git commit -m "feat(api): add AppError, health endpoint and local server"
```

---

### Task 4: Vercel entry và deploy backend lần đầu (ĐIỂM CHẶN)

**Files:**
- Create: `backend/api/index.rs`, `backend/vercel.json`, `backend/.vercelignore`
- Modify: `backend/Cargo.toml` (thêm `[[bin]] index`)

**Interfaces:**
- Consumes: `Config::from_env`, `db::lazy_pool`, `build_app`, `unavailable_app`, `AppState`
- Produces: project Vercel `bluey1-api` với URL production `https://<bluey1-api-domain>`; `GET /api/health` trả 200 trên production.

- [ ] **Step 1: Ghi `backend/api/index.rs`**

```rust
//! Entry cho Vercel (runtime Rust chính thức). vercel.json rewrite mọi path về /api/index.
use bluey1_api::{build_app, config::Config, db, state::AppState, unavailable_app};
use tower::ServiceBuilder;
use vercel_runtime::Error;
use vercel_runtime::axum::VercelLayer;

#[tokio::main]
async fn main() -> Result<(), Error> {
    tracing_subscriber::fmt().with_env_filter("info").init();

    let router = match Config::from_env() {
        Ok(config) => match db::lazy_pool(&config.database_url) {
            Ok(pool) => build_app(AppState { pool }, &config.allowed_origins),
            Err(e) => unavailable_app(format!("invalid DATABASE_URL: {e}")),
        },
        Err(e) => unavailable_app(e.to_string()),
    };

    let app = ServiceBuilder::new()
        .layer(VercelLayer::new())
        .service(router);
    vercel_runtime::run(app).await
}
```

Thêm vào `backend/Cargo.toml`, ngay **sau** khối `[[bin]]` của `server`:

```toml
# Vercel function: mỗi file trong api/ phải khai báo [[bin]] với tên riêng
[[bin]]
name = "index"
path = "api/index.rs"
```

- [ ] **Step 2: Ghi `backend/vercel.json` (runtime Rust chính thức, không cần khai báo `functions.runtime`)**

```json
{
  "$schema": "https://openapi.vercel.sh/vercel.json",
  "rewrites": [
    {
      "source": "/(.*)",
      "destination": "/api/index"
    }
  ]
}
```

- [ ] **Step 3: Ghi `backend/.vercelignore`**

```gitignore
target/**
!target/release
!target/x86_64-unknown-linux-gnu/release/**
!target/aarch64-unknown-linux-gnu/release/**
.env
```

- [ ] **Step 4: Kiểm tra entry Vercel biên dịch được và toàn bộ test vẫn PASS**

```bash
cd backend && cargo build --bin index && cargo test && cargo clippy --all-targets -- -D warnings; cd ..
```

Expected: build OK, mọi test PASS, clippy không cảnh báo.

- [ ] **Step 5: Commit**

```bash
git add backend/api backend/vercel.json backend/.vercelignore backend/Cargo.toml backend/Cargo.lock
git commit -m "feat(api): add Vercel entry using official Rust runtime"
```

- [ ] **Step 6: (Người dùng) Tạo project `bluey1-api` trên Vercel**

Trên vercel.com → **Add New… → Project** → import repo `congaquay753/bluey1`:
- **Project Name:** `bluey1-api`
- **Root Directory:** `backend`
- **Framework Preset:** Other
- **Environment Variables:** `DATABASE_URL` = chuỗi **Transaction pooler cổng 6543** (giống `backend/.env`); `ALLOWED_ORIGINS` để trống lúc này.

Sau khi tạo: **Settings → Functions → Function Region** chọn cùng region với Supabase (ví dụ Singapore `sin1`).

- [ ] **Step 7: Push và chờ deploy**

Hỏi người dùng trước khi push. Sau khi được đồng ý:

```bash
git push origin main
```

Theo dõi tab **Deployments** của `bluey1-api` tới khi trạng thái **Ready**. Nếu build lỗi, mở log build và dừng lại báo cáo (đừng đoán sửa).

- [ ] **Step 8: Kiểm tra production — đây là điểm chặn**

```bash
API=https://<bluey1-api-domain>
curl -s $API/api/health; echo
curl -s $API/api/nope; echo
```

Expected:
```
{"db":"connected","status":"ok"}
{"error":{"code":"not_found","message":"Resource not found"}}
```

Dòng thứ hai chứng minh Axum nhận được **đường dẫn gốc** (`/api/nope`) chứ không phải `/api/index` sau rewrite. **Nếu một trong hai sai thì DỪNG**, không làm Task 5 trở đi, và báo cáo lại phản hồi thực tế + log của function (Vercel → Deployments → Functions/Logs).

---

### Task 5: Áp migration lên Supabase và seed dữ liệu

**Files:** không đổi file trong repo.

**Interfaces:**
- Consumes: `backend/migrations/*`, `backend/seeds/dev.sql`
- Produces: DB Supabase có cột `slug`, `sort_order`, `is_published`, `updated_at`; RLS bật.

- [ ] **Step 1: (Người dùng) Lấy chuỗi Session pooler (cổng 5432)**

Supabase → **Connect** → **Session pooler**. Chuỗi này **chỉ** dùng cho bước này, không lưu vào repo. Trong Git Bash:

```bash
read -rs SUPABASE_SESSION_URL   # dán chuỗi rồi Enter (không hiện ra màn hình)
export SUPABASE_SESSION_URL
```

- [ ] **Step 2: Sao lưu dữ liệu trước khi migrate**

Supabase hiện dùng Postgres 17, nên dùng `pg_dump` 17 trong Docker. File sao lưu nằm **ngoài** repo:

```bash
docker run --rm postgres:17-alpine pg_dump "$SUPABASE_SESSION_URL" --schema=public --no-owner > "$HOME/bluekey-backup-$(date +%Y%m%d).sql"
ls -la "$HOME"/bluekey-backup-*.sql
```

Expected: file có dung lượng > 0, chứa `CREATE TABLE public.characters`. Nếu `pg_dump` báo lệch phiên bản server, đổi image sang đúng phiên bản được báo (ví dụ `postgres:18-alpine`).

- [ ] **Step 3: Kiểm tra dữ liệu favorites trước khi migrate**

Migration thêm `CHECK (item_type IN ('character','episode','activity'))`. Chạy trong Supabase SQL Editor:

```sql
select item_type, count(*) from favorites group by item_type;
```

Expected: chỉ có các giá trị `character`, `episode`, `activity` (hoặc bảng trống). Nếu có giá trị khác thì **DỪNG** và hỏi người dùng cách xử lý (đổi tên hay xóa các dòng đó) — không tự xóa dữ liệu.

- [ ] **Step 4: Chạy migration**

```bash
cd backend && sqlx migrate run --database-url "$SUPABASE_SESSION_URL" && sqlx migrate info --database-url "$SUPABASE_SESSION_URL"; cd ..
```

Expected:
```
Applied 1/migrate baseline (...)
Applied 2/migrate content fields (...)
1/installed baseline
2/installed content fields
```

- [ ] **Step 5: Kiểm tra kết quả trong Supabase SQL Editor**

```sql
select slug, name, sort_order, is_published from characters order by sort_order, name;

select relname, relrowsecurity
from pg_class
where relnamespace = 'public'::regnamespace
  and relname in ('characters','episodes','activities','favorites','feedbacks','_sqlx_migrations');
```

Expected: mọi nhân vật cũ đều có `slug`; cả 6 dòng `relrowsecurity = true`.

- [ ] **Step 6: (Tùy chọn, hỏi người dùng) Seed dữ liệu mẫu**

Chỉ làm nếu người dùng muốn thêm 3 nhân vật mẫu. Dán nội dung `backend/seeds/dev.sql` vào Supabase SQL Editor và Run. Ngoài ra, có thể trỏ ảnh của một nhân vật có sẵn tới ảnh local:

```sql
update characters set image_url = '/images/characters/character-1.png' where slug = '<slug-nhan-vat>';
```

- [ ] **Step 7: Kiểm tra lại production health**

```bash
curl -s https://<bluey1-api-domain>/api/health; echo
```

Expected: `{"db":"connected","status":"ok"}`.

---

### Task 6: Tính năng mẫu `characters` (backend)

**Files:**
- Create: `backend/src/features/characters/mod.rs`, `backend/src/features/characters/model.rs`, `backend/src/features/characters/repo.rs`, `backend/tests/characters.rs`
- Modify: `backend/src/features/mod.rs`, `backend/src/lib.rs` (thêm 1 dòng merge)

**Interfaces:**
- Consumes: `AppState`, `AppError`, `response::ok`, `migrated_db()`, `get_json()`
- Produces:
  - `GET /api/characters` → `200 {"data":[Character]}` (chỉ `is_published`, sắp theo `sort_order, name`)
  - `GET /api/characters/{slug}` → `200 {"data":Character}` hoặc `404 {"error":{"code":"not_found",...}}`
  - JSON `Character`: `id, slug, name, role, bio, image_url, sort_order, created_at, updated_at`
  - `bluey1_api::features::characters::{routes, Character}`

- [ ] **Step 1: Viết test trước — `backend/tests/characters.rs`**

```rust
mod common;

use axum::http::StatusCode;
use sqlx::PgPool;

async fn seed(pool: &PgPool) {
    sqlx::query(
        "INSERT INTO characters (name, slug, role, sort_order, is_published) VALUES
            ('Zed', 'zed', 'Friend', 2, true),
            ('Amy', 'amy', 'Hero', 1, true),
            ('Hidden', 'hidden', NULL, 0, false)",
    )
    .execute(pool)
    .await
    .unwrap();
}

#[tokio::test]
async fn list_returns_only_published_sorted() {
    let pool = common::migrated_db().await;
    seed(&pool).await;
    let (status, body) = common::get_json(pool, "/api/characters").await;

    assert_eq!(status, StatusCode::OK);
    let slugs: Vec<&str> = body["data"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| c["slug"].as_str().unwrap())
        .collect();
    assert_eq!(slugs, vec!["amy", "zed"]);
}

#[tokio::test]
async fn show_returns_character_by_slug() {
    let pool = common::migrated_db().await;
    seed(&pool).await;
    let (status, body) = common::get_json(pool, "/api/characters/amy").await;

    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["data"]["name"], "Amy");
    assert_eq!(body["data"]["role"], "Hero");
}

#[tokio::test]
async fn show_hides_unpublished_and_missing() {
    let pool = common::migrated_db().await;
    seed(&pool).await;
    let (hidden, _) = common::get_json(pool.clone(), "/api/characters/hidden").await;
    let (missing, body) = common::get_json(pool, "/api/characters/nope").await;

    assert_eq!(hidden, StatusCode::NOT_FOUND);
    assert_eq!(missing, StatusCode::NOT_FOUND);
    assert_eq!(body["error"]["code"], "not_found");
}
```

- [ ] **Step 2: Chạy test, xác nhận FAIL**

```bash
cd backend && cargo test --test characters; cd ..
```

Expected: 3 test FAIL — `list_returns_only_published_sorted` nhận `404` thay vì `200`.

- [ ] **Step 3: Ghi `backend/src/features/characters/model.rs`**

```rust
use chrono::{DateTime, Utc};
use serde::Serialize;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct Character {
    pub id: Uuid,
    pub slug: String,
    pub name: String,
    pub role: Option<String>,
    pub bio: Option<String>,
    pub image_url: Option<String>,
    pub sort_order: i32,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}
```

- [ ] **Step 4: Ghi `backend/src/features/characters/repo.rs`**

```rust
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
```

- [ ] **Step 5: Ghi `backend/src/features/characters/mod.rs`**

```rust
//! Tính năng mẫu. Thêm tính năng mới: chép thư mục này, đổi model + SQL,
//! rồi thêm `.merge(features::<ten>::routes())` trong lib.rs.
mod model;
mod repo;

pub use model::Character;

use axum::{
    Router,
    extract::{Path, State},
    response::IntoResponse,
    routing::get,
};

use crate::{error::AppError, response::ok, state::AppState};

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/characters", get(list))
        .route("/characters/{slug}", get(show))
}

async fn list(State(state): State<AppState>) -> Result<impl IntoResponse, AppError> {
    let items = repo::list_published(&state.pool).await?;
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
```

- [ ] **Step 6: Đăng ký tính năng — ghi đè `backend/src/features/mod.rs`**

```rust
pub mod characters;
pub mod health;
```

Trong `backend/src/lib.rs`, đổi dòng:

```rust
    let api = Router::new().merge(features::health::routes());
```

thành:

```rust
    let api = Router::new()
        .merge(features::health::routes())
        .merge(features::characters::routes());
```

(Đây chính là "khuôn" cho mọi tính năng sau: thêm thư mục + một dòng `.merge`.)

- [ ] **Step 7: Chạy toàn bộ test, xác nhận PASS**

```bash
cd backend && cargo test && cargo clippy --all-targets -- -D warnings && cargo fmt --check; cd ..
```

Expected: tất cả PASS (`config` 2, `characters` 3, `health` 2, `migrations` 1, `unavailable` 1), clippy và fmt sạch.

- [ ] **Step 8: Kiểm tra local với Supabase**

```bash
cd backend && cargo run --bin server
# terminal khác:
curl -s localhost:8080/api/characters | head -c 400; echo
```

Expected: `{"data":[{"id":"...","slug":"...","name":"...",...}]}`.

- [ ] **Step 9: Commit, push (hỏi người dùng trước) và kiểm tra production**

```bash
git add backend/src backend/tests/characters.rs
git commit -m "feat(api): add characters feature as the template feature"
git push origin main
```

Sau khi deploy `bluey1-api` Ready:

```bash
curl -s https://<bluey1-api-domain>/api/characters | head -c 400; echo
```

Expected: `{"data":[...]}` chứa nhân vật thật trên Supabase.

---

### Task 7: Nền tảng frontend (config, token, layout, UI dùng chung)

**Files:**
- Modify: `frontend/next.config.ts`, `frontend/src/app/globals.css`, `frontend/src/app/layout.tsx`, `frontend/src/app/page.tsx`
- Move: `frontend/public/LOGO.png` → `frontend/public/images/brand/logo.png`; `frontend/public/Banner.png` → `frontend/public/images/home/banner.png`; `frontend/public/Character1.png` → `frontend/public/images/characters/character-1.png`
- Delete (đã xóa trên đĩa, cần ghi nhận vào git): `frontend/public/{file,globe,next,vercel,window}.svg`
- Create: `frontend/.env.example`, `frontend/public/images/placeholder.svg`, `frontend/src/config/site.ts`, `frontend/src/components/layout/Header.tsx`, `frontend/src/components/layout/Footer.tsx`, `frontend/src/components/ui/Container.tsx`, `frontend/src/components/ui/Card.tsx`, `frontend/src/components/ui/Button.tsx`, `frontend/src/components/ui/SectionTitle.tsx`, `frontend/src/app/error.tsx`, `frontend/src/app/not-found.tsx`

**Interfaces:**
- Consumes: không có (chưa gọi API)
- Produces:
  - `siteConfig: { name: "Bluekey", description, logo: {src,width,height}, nav: {label,href}[] }` từ `@/config/site`
  - Component: `Container({children, className?})`, `Card({children, className?})`, `Button(ButtonHTMLAttributes)`, `SectionTitle({children})`, `Header()`, `Footer()`
  - Tailwind token: màu `background, foreground, muted, surface, border, brand-sky, brand-blue, brand-orange, brand-cream, brand-green`; font `font-display`, `font-sans`; bo góc `rounded-card`
  - Rewrite: `/api/:path*` → `${API_URL}/api/:path*`

Frontend không có test tự động trong Phase 1 (theo spec mục 8): cổng chất lượng là `npm run lint` + `npm run build` + kiểm tra trực quan.

- [ ] **Step 1: Sắp xếp ảnh**

```bash
cd frontend/public
mkdir -p images/brand images/home images/characters
git mv -f LOGO.png images/brand/logo.png 2>/dev/null || mv LOGO.png images/brand/logo.png
git mv -f Banner.png images/home/banner.png 2>/dev/null || mv Banner.png images/home/banner.png
git mv -f Character1.png images/characters/character-1.png 2>/dev/null || mv Character1.png images/characters/character-1.png
cd ../..
find frontend/public -type f
```

Expected: chỉ còn `images/brand/logo.png`, `images/home/banner.png`, `images/characters/character-1.png`.

- [ ] **Step 2: Ghi `frontend/public/images/placeholder.svg`**

```xml
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 400 400" width="400" height="400">
  <rect width="400" height="400" fill="#f5f9fc"/>
  <circle cx="200" cy="170" r="70" fill="#88c9f2"/>
  <ellipse cx="200" cy="320" rx="120" ry="60" fill="#88c9f2"/>
</svg>
```

- [ ] **Step 3: Ghi `frontend/next.config.ts`**

Khôi phục loader Tailwind (bản đang sửa dở đã bỏ mất, khiến Tailwind không chạy), giữ `remotePatterns`, thêm `rewrites`. `cacheComponents`/`partialPrefetching` của bản gốc **không** đưa lại: trang đọc dữ liệu theo từng request qua `connection()`.

```ts
import type { NextConfig } from "next";

// URL của backend (Axum). Chỉ dùng phía server, không có tiền tố NEXT_PUBLIC_.
const apiUrl = process.env.API_URL ?? "http://localhost:8080";

const nextConfig: NextConfig = {
  // Tailwind v4 chạy qua loader của Turbopack (theo docs Next 16: app/getting-started/css.md).
  turbopack: {
    rules: {
      "*.css": {
        loaders: ["@tailwindcss/turbopack"],
      },
    },
  },
  // Ảnh nội dung lưu trên Supabase Storage (bucket công khai "media").
  images: {
    remotePatterns: [
      {
        protocol: "https",
        hostname: "**.supabase.co",
        pathname: "/storage/v1/object/public/media/**",
      },
    ],
  },
  // Trình duyệt gọi /api/* trên cùng domain FE; Next chuyển tiếp sang backend.
  async rewrites() {
    return [
      {
        source: "/api/:path*",
        destination: `${apiUrl}/api/:path*`,
      },
    ];
  },
};

export default nextConfig;
```

- [ ] **Step 4: Ghi `frontend/.env.example` và tạo `.env.local` nếu thiếu**

```dotenv
# Chép thành frontend/.env.local. KHÔNG commit file .env.local.
# URL backend (không có / ở cuối). Local: cargo run --bin server
API_URL=http://localhost:8080
```

```bash
grep -q '^API_URL=' frontend/.env.local 2>/dev/null && echo "API_URL present" || echo 'API_URL=http://localhost:8080' >> frontend/.env.local
```

- [ ] **Step 5: Ghi `frontend/src/app/globals.css`**

```css
@import "tailwindcss";

/*
  Design token của Bluekey. Đổi phong cách = sửa ở đây.
  Hiện tại: nền trắng, màu nhấn kiểu Bluey (xanh trời, cam, navy).
*/
@theme inline {
  --color-background: #ffffff;
  --color-foreground: #1f3a5f;
  --color-muted: #5b6b80;
  --color-surface: #f5f9fc;
  --color-border: #e3ebf3;

  --color-brand-sky: #88c9f2;
  --color-brand-blue: #3d8bd9;
  --color-brand-orange: #f29b38;
  --color-brand-cream: #fff6e0;
  --color-brand-green: #9bcb6a;

  --font-display: var(--font-baloo), ui-rounded, system-ui, sans-serif;
  --font-sans: var(--font-nunito), system-ui, sans-serif;

  --radius-card: 1.5rem;
}

body {
  background: var(--color-background);
  color: var(--color-foreground);
}
```

- [ ] **Step 6: Ghi `frontend/src/config/site.ts`**

```ts
// Cấu hình chung của trang. Thêm trang vào menu = thêm 1 dòng trong `nav`.
export const siteConfig = {
  name: "Bluekey",
  description: "Meet the characters, watch episodes and find fun activities.",
  logo: { src: "/images/brand/logo.png", width: 651, height: 426 },
  nav: [{ label: "Home", href: "/" }],
} as const;

export type NavItem = (typeof siteConfig.nav)[number];
```

- [ ] **Step 7: Ghi các component UI dùng chung**

`frontend/src/components/ui/Container.tsx`:

```tsx
import type { ReactNode } from "react";

export function Container({ children, className = "" }: { children: ReactNode; className?: string }) {
  return <div className={`mx-auto w-full max-w-6xl px-4 sm:px-6 ${className}`}>{children}</div>;
}
```

`frontend/src/components/ui/Card.tsx`:

```tsx
import type { ReactNode } from "react";

export function Card({ children, className = "" }: { children: ReactNode; className?: string }) {
  return (
    <div
      className={`overflow-hidden rounded-card border border-border bg-background shadow-sm transition hover:-translate-y-1 hover:shadow-md ${className}`}
    >
      {children}
    </div>
  );
}
```

`frontend/src/components/ui/Button.tsx`:

```tsx
import type { ButtonHTMLAttributes } from "react";

export function Button({ className = "", ...props }: ButtonHTMLAttributes<HTMLButtonElement>) {
  return (
    <button
      className={`rounded-full bg-brand-orange px-5 py-2 font-display font-semibold text-white transition hover:brightness-110 ${className}`}
      {...props}
    />
  );
}
```

`frontend/src/components/ui/SectionTitle.tsx`:

```tsx
import type { ReactNode } from "react";

export function SectionTitle({ children }: { children: ReactNode }) {
  return (
    <h2 className="font-display text-3xl font-bold text-foreground sm:text-4xl">{children}</h2>
  );
}
```

- [ ] **Step 8: Ghi Header và Footer**

`frontend/src/components/layout/Header.tsx`:

```tsx
import Image from "next/image";
import Link from "next/link";

import { Container } from "@/components/ui/Container";
import { siteConfig } from "@/config/site";

export function Header() {
  return (
    <header className="border-b border-border bg-background">
      <Container className="flex h-20 items-center justify-between">
        <Link href="/" className="flex items-center gap-2" aria-label={`${siteConfig.name} home`}>
          <Image
            src={siteConfig.logo.src}
            alt={siteConfig.name}
            width={siteConfig.logo.width}
            height={siteConfig.logo.height}
            className="h-12 w-auto"
            priority
          />
        </Link>
        <nav>
          <ul className="flex gap-6 font-display text-lg font-semibold">
            {siteConfig.nav.map((item) => (
              <li key={item.href}>
                <Link href={item.href} className="hover:text-brand-blue">
                  {item.label}
                </Link>
              </li>
            ))}
          </ul>
        </nav>
      </Container>
    </header>
  );
}
```

`frontend/src/components/layout/Footer.tsx`:

```tsx
import { Container } from "@/components/ui/Container";
import { siteConfig } from "@/config/site";

export function Footer() {
  return (
    <footer className="mt-16 border-t border-border bg-surface">
      <Container className="py-8 text-sm text-muted">
        <p>
          © {new Date().getFullYear()} {siteConfig.name}. A fan-made learning project.
        </p>
      </Container>
    </footer>
  );
}
```

- [ ] **Step 9: Ghi `frontend/src/app/layout.tsx`**

```tsx
import type { Metadata } from "next";
import { Baloo_2, Nunito } from "next/font/google";

import { Footer } from "@/components/layout/Footer";
import { Header } from "@/components/layout/Header";
import { siteConfig } from "@/config/site";

import "./globals.css";

const baloo = Baloo_2({ variable: "--font-baloo", subsets: ["latin"] });
const nunito = Nunito({ variable: "--font-nunito", subsets: ["latin"] });

export const metadata: Metadata = {
  title: { default: siteConfig.name, template: `%s | ${siteConfig.name}` },
  description: siteConfig.description,
};

export default function RootLayout({ children }: LayoutProps<"/">) {
  return (
    <html lang="en" className={`${baloo.variable} ${nunito.variable} h-full antialiased`}>
      <body className="flex min-h-full flex-col font-sans">
        <Header />
        <main className="flex-1">{children}</main>
        <Footer />
      </body>
    </html>
  );
}
```

- [ ] **Step 10: Ghi `frontend/src/app/error.tsx` và `frontend/src/app/not-found.tsx`**

`frontend/src/app/error.tsx`:

```tsx
"use client";

import { Button } from "@/components/ui/Button";
import { Container } from "@/components/ui/Container";

export default function Error({ reset }: { error: Error & { digest?: string }; reset: () => void }) {
  return (
    <Container className="space-y-4 py-20 text-center">
      <h1 className="font-display text-3xl font-bold">Oops, something went wrong</h1>
      <p className="text-muted">We couldn&apos;t load this page. Please try again.</p>
      <Button onClick={() => reset()}>Try again</Button>
    </Container>
  );
}
```

`frontend/src/app/not-found.tsx`:

```tsx
import Link from "next/link";

import { Container } from "@/components/ui/Container";

export default function NotFound() {
  return (
    <Container className="space-y-4 py-20 text-center">
      <h1 className="font-display text-3xl font-bold">Page not found</h1>
      <p className="text-muted">This page wandered off to play.</p>
      <Link href="/" className="font-semibold text-brand-blue hover:underline">
        Back to home
      </Link>
    </Container>
  );
}
```

- [ ] **Step 11: Ghi `frontend/src/app/page.tsx` tạm thời (chỉ banner, Task 8 thêm nhân vật)**

```tsx
import Image from "next/image";

import { Container } from "@/components/ui/Container";

export default function HomePage() {
  return (
    <section className="bg-background">
      <Container className="py-6">
        <Image
          src="/images/home/banner.png"
          alt="Welcome to Bluekey"
          width={1075}
          height={457}
          className="h-auto w-full rounded-card"
          priority
        />
      </Container>
    </section>
  );
}
```

- [ ] **Step 12: Lint và build**

```bash
cd frontend && npm run lint && npm run build; cd ..
```

Expected: lint không lỗi; build in `✓ Compiled successfully` và bảng route có `/`.

- [ ] **Step 13: Kiểm tra trực quan**

```bash
cd frontend && npm run dev
```

Mở http://localhost:3000. Expected: nền trắng, header có logo + menu "Home" (font Baloo 2), banner bo góc, footer "© 2026 Bluekey. A fan-made learning project." Mở http://localhost:3000/khong-ton-tai → trang "Page not found". Dừng bằng Ctrl+C.

- [ ] **Step 14: Commit**

```bash
git add frontend/next.config.ts frontend/.env.example frontend/public frontend/src
git status --short frontend   # bảo đảm KHÔNG có .env.local
git commit -m "feat(web): add Bluekey layout, design tokens and shared UI"
```

---

### Task 8: Trang chủ hiển thị nhân vật từ API

**Files:**
- Create: `frontend/src/lib/api/types.ts`, `frontend/src/lib/api/server.ts`, `frontend/src/lib/api/characters.ts`, `frontend/src/components/ui/SmartImage.tsx`, `frontend/src/components/characters/CharacterCard.tsx`, `frontend/src/components/characters/CharacterGrid.tsx`
- Modify: `frontend/src/app/page.tsx`

**Interfaces:**
- Consumes: `GET /api/characters` (Task 6); `Container`, `Card`, `SectionTitle` (Task 7)
- Produces:
  - `type ApiData<T> = { data: T }`, `type ApiErrorBody`, `type Character` (khớp JSON backend) từ `@/lib/api/types`
  - `class ApiError { status: number; code: string }`, `apiGet<T>(path: string): Promise<T>` từ `@/lib/api/server` (chỉ dùng trong Server Component)
  - `getCharacters(): Promise<Character[]>` từ `@/lib/api/characters`
  - `SmartImage` (client component; nhận `src: string | null | undefined`, fallback `/images/placeholder.svg`)
  - Khuôn cho tính năng sau: `lib/api/<feature>.ts` + `components/<feature>/` + route trong `app/`.

- [ ] **Step 1: Ghi `frontend/src/lib/api/types.ts`**

```ts
// Kiểu dữ liệu khớp với phản hồi của backend.

/** Vỏ thành công: { "data": ... } */
export type ApiData<T> = { data: T };

/** Vỏ lỗi: { "error": { "code", "message" } } */
export type ApiErrorBody = {
  error: { code: string; message: string };
};

export type Character = {
  id: string;
  slug: string;
  name: string;
  role: string | null;
  bio: string | null;
  image_url: string | null;
  sort_order: number;
  created_at: string;
  updated_at: string;
};
```

- [ ] **Step 2: Ghi `frontend/src/lib/api/server.ts`**

`await connection()` báo cho Next 16 rằng trang phải render theo từng request (không prerender lúc build, khi đó backend có thể chưa chạy), nên nội dung sửa trong DB hiện ngay. Xem `frontend/node_modules/next/dist/docs/app/api-reference/functions/connection.md`.

```ts
// Gọi backend từ Server Component. KHÔNG import file này trong Client Component.
import { connection } from "next/server";

import type { ApiData, ApiErrorBody } from "./types";

export class ApiError extends Error {
  constructor(
    public readonly status: number,
    public readonly code: string,
    message: string,
  ) {
    super(message);
    this.name = "ApiError";
  }
}

function apiBaseUrl(): string {
  const url = process.env.API_URL;
  if (!url) {
    throw new Error("API_URL is not set. Add it to frontend/.env.local (local) or Vercel env.");
  }
  return url.replace(/\/+$/, "");
}

/**
 * GET `${API_URL}/api${path}` và trả về phần `data`.
 * Ném ApiError khi backend trả lỗi (vd: 404 -> code "not_found").
 */
export async function apiGet<T>(path: string): Promise<T> {
  // Render theo từng request (không prerender lúc build) để nội dung sửa trong DB hiện ngay.
  await connection();

  const res = await fetch(`${apiBaseUrl()}/api${path}`, { cache: "no-store" });

  if (!res.ok) {
    const body = (await res.json().catch(() => null)) as ApiErrorBody | null;
    throw new ApiError(
      res.status,
      body?.error.code ?? "unknown",
      body?.error.message ?? `Request to ${path} failed with status ${res.status}`,
    );
  }

  const body = (await res.json()) as ApiData<T>;
  return body.data;
}
```

- [ ] **Step 3: Ghi `frontend/src/lib/api/characters.ts`**

```ts
import { apiGet } from "./server";
import type { Character } from "./types";

export function getCharacters(): Promise<Character[]> {
  return apiGet<Character[]>("/characters");
}
```

- [ ] **Step 4: Ghi `frontend/src/components/ui/SmartImage.tsx`**

```tsx
"use client";

import Image, { type ImageProps } from "next/image";
import { useState } from "react";

const PLACEHOLDER = "/images/placeholder.svg";

type SmartImageProps = Omit<ImageProps, "src"> & { src: string | null | undefined };

/**
 * Ảnh nhận URL Supabase hoặc đường dẫn /images/...; rỗng hoặc lỗi tải -> ảnh placeholder.
 */
export function SmartImage({ src, alt, ...props }: SmartImageProps) {
  const [failedSrc, setFailedSrc] = useState<string | null>(null);
  const usable = src && src !== failedSrc ? src : PLACEHOLDER;

  return (
    <Image
      {...props}
      src={usable}
      alt={alt}
      // next/image không tối ưu SVG mặc định; SVG phục vụ thẳng.
      unoptimized={usable.endsWith(".svg")}
      onError={() => setFailedSrc(src ?? null)}
    />
  );
}
```

- [ ] **Step 5: Ghi component nhân vật**

`frontend/src/components/characters/CharacterCard.tsx`:

```tsx
import { Card } from "@/components/ui/Card";
import { SmartImage } from "@/components/ui/SmartImage";
import type { Character } from "@/lib/api/types";

export function CharacterCard({ character }: { character: Character }) {
  return (
    <Card>
      <div className="relative aspect-square bg-brand-cream">
        <SmartImage
          src={character.image_url}
          alt={character.name}
          fill
          sizes="(min-width: 1024px) 25vw, (min-width: 640px) 33vw, 50vw"
          className="object-contain p-4"
        />
      </div>
      <div className="p-4">
        <h3 className="font-display text-xl font-bold">{character.name}</h3>
        {character.role && <p className="text-sm text-muted">{character.role}</p>}
      </div>
    </Card>
  );
}
```

`frontend/src/components/characters/CharacterGrid.tsx`:

```tsx
import type { Character } from "@/lib/api/types";

import { CharacterCard } from "./CharacterCard";

export function CharacterGrid({ characters }: { characters: Character[] }) {
  if (characters.length === 0) {
    return <p className="rounded-card bg-surface p-8 text-center text-muted">No characters yet. Check back soon!</p>;
  }

  return (
    <ul className="grid grid-cols-2 gap-4 sm:grid-cols-3 lg:grid-cols-4">
      {characters.map((character) => (
        <li key={character.id}>
          <CharacterCard character={character} />
        </li>
      ))}
    </ul>
  );
}
```

- [ ] **Step 6: Ghi `frontend/src/app/page.tsx`**

```tsx
import Image from "next/image";

import { CharacterGrid } from "@/components/characters/CharacterGrid";
import { Container } from "@/components/ui/Container";
import { SectionTitle } from "@/components/ui/SectionTitle";
import { getCharacters } from "@/lib/api/characters";

export default async function HomePage() {
  const characters = await getCharacters();

  return (
    <>
      <section className="bg-background">
        <Container className="py-6">
          <Image
            src="/images/home/banner.png"
            alt="Welcome to Bluekey"
            width={1075}
            height={457}
            className="h-auto w-full rounded-card"
            priority
          />
        </Container>
      </section>

      <section>
        <Container className="space-y-6 py-10">
          <SectionTitle>Meet the characters</SectionTitle>
          <CharacterGrid characters={characters} />
        </Container>
      </section>
    </>
  );
}
```

- [ ] **Step 7: Lint và build**

```bash
cd frontend && npm run lint && npm run build; cd ..
```

Expected: lint sạch; trong bảng route, `/` có ký hiệu `ƒ` (Dynamic). Nếu `/` là `○` (Static) thì `connection()` chưa được gọi — kiểm tra lại `server.ts`.

- [ ] **Step 8: Kiểm tra end-to-end trên máy**

Terminal 1:
```bash
cd backend && cargo run --bin server
```
Terminal 2:
```bash
cd frontend && npm run dev
```
Terminal 3:
```bash
curl -s localhost:3000/api/health; echo
curl -s localhost:3000 | grep -o "Meet the characters" | head -1
```

Expected: `{"db":"connected","status":"ok"}` (rewrite chạy) và `Meet the characters`. Mở http://localhost:3000: thấy lưới nhân vật lấy từ Supabase; nhân vật không có ảnh hiện placeholder xanh. Tắt backend (Ctrl+C ở terminal 1) rồi tải lại trang → hiện "Oops, something went wrong" + nút "Try again". Bật lại backend, bấm "Try again" → trang hồi phục.

- [ ] **Step 9: Commit**

```bash
git add frontend/src
git commit -m "feat(web): show characters from the API on the home page"
```

---

### Task 9: Deploy frontend và kiểm tra tiêu chí hoàn thành

**Files:** không đổi file (trừ khi kiểm tra phát hiện lỗi).

**Interfaces:**
- Consumes: production `bluey1-api` (Task 4, 6)
- Produces: production `bluey1-web` hiển thị nhân vật từ Supabase qua backend.

- [ ] **Step 1: (Người dùng) Tạo project `bluey1-web` trên Vercel**

vercel.com → **Add New… → Project** → import lại repo `congaquay753/bluey1`:
- **Project Name:** `bluey1-web`
- **Root Directory:** `frontend`
- **Framework Preset:** Next.js
- **Environment Variables:** `API_URL` = `https://<bluey1-api-domain>` (không có `/` cuối)

Sau đó **Settings → Functions → Function Region** chọn cùng region với Supabase.

- [ ] **Step 2: Push (hỏi người dùng trước) và chờ cả hai project Ready**

```bash
git push origin main
```

- [ ] **Step 3: Đặt `ALLOWED_ORIGINS` cho backend**

Trong project `bluey1-api` → Settings → Environment Variables: `ALLOWED_ORIGINS` = `https://<bluey1-web-domain>`. Sau đó **Redeploy** bản production mới nhất của `bluey1-api` (biến môi trường chỉ có hiệu lực sau khi redeploy).

- [ ] **Step 4: Kiểm tra tiêu chí hoàn thành (spec mục 10)**

```bash
API=https://<bluey1-api-domain>
WEB=https://<bluey1-web-domain>
curl -s $API/api/health; echo
curl -s $WEB/api/health; echo
curl -s $WEB | grep -o "Meet the characters" | head -1
cd backend && cargo test; cd ..
cd frontend && npm run lint && npm run build; cd ..
```

Expected:
- 2 dòng `{"db":"connected","status":"ok"}` (trực tiếp và qua rewrite của web)
- `Meet the characters`
- `cargo test`, `npm run lint`, `npm run build` đều PASS

Mở `$WEB` trên trình duyệt (cả trên điện thoại): logo, banner và nhân vật từ Supabase hiển thị đúng.

- [ ] **Step 5: Dọn Docker test (tùy chọn)**

```bash
cd backend && docker compose -f docker-compose.test.yml down -v; cd ..
```

