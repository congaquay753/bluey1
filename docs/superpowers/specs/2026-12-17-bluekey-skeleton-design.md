# Bluekey — Thiết kế khung chạy thông suốt (Phase 1, phần 1)

- **Ngày:** 2026-12-17
- **Phạm vi:** Khung end-to-end FE ↔ BE ↔ DB, chạy local và trên Vercel. Chỉ gồm `health` và tính năng mẫu `characters`.
- **Ngoài phạm vi:** episodes, activities, favorites, feedbacks (mỗi cái có spec riêng ở các phần sau, làm theo khuôn của spec này).

## 1. Mục tiêu & ưu tiên

Website **Bluekey**, phong cách lấy cảm hứng từ bluey.tv, ngôn ngữ **tiếng Anh**. Giai đoạn này làm giao diện thô trên nền trắng.

"Dễ chỉnh sửa linh hoạt" theo thứ tự ưu tiên:
1. **(C) Code dễ mở rộng:** thêm tính năng bằng cách chép một khuôn có sẵn.
2. **(A) Nội dung qua dữ liệu:** sửa nhân vật, ảnh, thứ tự hiển thị trong DB mà không cần deploy lại.
3. **(B) Giao diện qua token:** màu, font, bo góc gom trong `globals.css`.

Hình ảnh: **ảnh tự làm hoặc miễn phí bản quyền**, không dùng ảnh chính thức của Bluey.

## 2. Stack & kiến trúc

- BE: Rust, Axum, SQLx, chạy trên Vercel (Rust runtime). Project Vercel `bluey1-api`, Root Directory là `backend`.
- FE: Next.js 16 (App Router), TypeScript, Tailwind v4, trên Vercel. Project `bluey1-web`, Root Directory là `frontend`.
- DB: PostgreSQL trên Supabase. Ảnh nội dung để trong bucket công khai `media` của Supabase Storage.

**Cách nối FE và BE:** FE dùng Next.js `rewrites` chuyển `/api/:path*` sang `${API_URL}/api/:path*`.
- Server Component gọi thẳng `API_URL` (biến chỉ có ở server, không có tiền tố `NEXT_PUBLIC_`).
- Client Component gọi đường dẫn tương đối `/api/...`.
- Trình duyệt chỉ thấy một domain. Axum vẫn giữ `CorsLayer` theo `ALLOWED_ORIGINS` để dự phòng, Khi biến này trống thì **không cho phép origin nào khác** (không bao giờ dùng `Any`).

## 3. Chuẩn bị

### 3.1 Công cụ trên máy (Windows)
- Rust qua rustup, kèm Visual Studio Build Tools (Desktop development with C++).
- `cargo install sqlx-cli --no-default-features --features rustls,postgres`
- `npm i -g vercel`
- Node 24, Git: đã có.

### 3.2 Supabase
- **Transaction pooler (cổng 6543):** dùng cho BE lúc chạy, cả trên máy lẫn Vercel. Bắt buộc `statement_cache_capacity(0)`.
- **Session pooler hoặc kết nối trực tiếp (cổng 5432):** chỉ dùng cho `sqlx migrate run`.
- Bật **RLS trên cả 5 bảng, không tạo policy nào**. BE dùng role `postgres` nên không bị ảnh hưởng, còn anon key thì không đọc được dữ liệu, kể cả email trong `feedbacks`.
- Bucket công khai `media`, gồm các thư mục `characters/`, `episodes/`, `activities/`, `site/`.
- Ghi lại region của Supabase để đặt Function Region của Vercel cùng nơi.

### 3.3 Vercel
- `bluey1-api`: biến môi trường `DATABASE_URL` (6543), `ALLOWED_ORIGINS` (domain của `bluey1-web`).
- `bluey1-web`: biến môi trường `API_URL` (domain production của `bluey1-api`).
- Phase 1 chỉ nối Production với Production. Bản Preview của BE có Deployment Protection nên FE gọi vào sẽ bị 401. Khi cần dùng Preview thì bật "Protection Bypass for Automation" và gửi kèm header bypass từ FE.

### 3.4 Tài nguyên thiết kế
Hiện có: logo, 1 ảnh nhân vật, banner. Đổi tên và chuyển chỗ như sau (Vercel phân biệt chữ hoa thường trong tên file):

| Hiện tại | Mới |
|---|---|
| `public/LOGO.png` | `public/images/brand/logo.png` |
| `public/Banner.png` | `public/images/home/banner.png` |
| `public/Character1.png` | `public/images/characters/character-1.png` |

Cần bổ sung về sau (không chặn khung):

| Loại | Số lượng | Kích thước |
|---|---|---|
| Banner mobile | 1 | 800×1000 |
| Ảnh nhân vật | 6–8 | 800×800 |
| Thumbnail tập phim | 8–12 | 1280×720 |
| Ảnh xem trước hoạt động | 6–8 | 600×800, kèm PDF |
| Họa tiết trang trí | 3–5 | SVG |
| Favicon, ảnh OG | 1 + 1 | 512×512, 1200×630 |

- Font: Baloo 2 cho tiêu đề, Nunito cho nội dung, lấy từ Google Fonts qua `next/font`.
- Thiếu ảnh thì dùng ảnh placeholder.

## 4. Database

### 4.1 Hiện trạng (đã tạo bằng tay trên Supabase)
- `characters(id uuid pk, name text not null, role, bio, image_url, created_at)`
- `episodes(id, title not null, season int not null default 1, episode_number, description, video_url, thumbnail_url, created_at)`
- `activities(id, title not null, category, description, file_url, preview_url, created_at)`
- `favorites(id, user_key text not null, item_type text not null, item_id uuid not null, created_at)`
- `feedbacks(id, sender_name text not null, email, message text not null, created_at)`

Mọi `id` có mặc định là `gen_random_uuid()`, mọi `created_at timestamptz not null default now()`.

### 4.2 Migration (`backend/migrations/`)
- `0001_baseline.sql`: tạo đúng cấu trúc ở 4.1 bằng `CREATE TABLE IF NOT EXISTS`. Chạy trên DB hiện có thì không thay đổi gì, chạy trên DB mới thì dựng lại đủ bảng.
- `0002_content_fields.sql`, viết theo kiểu idempotent (`ADD COLUMN IF NOT EXISTS`, ràng buộc kiểm tra trước khi tạo):
  - `characters`, `episodes`, `activities`: thêm `slug text`, `sort_order int not null default 0`, `is_published boolean not null default true`, `updated_at timestamptz not null default now()`.
  - Điền `slug` cho bản ghi cũ từ `name`/`title` (chữ thường, gạch nối, thêm hậu tố khi trùng), sau đó đặt `slug` là `NOT NULL UNIQUE`.
  - Trigger cập nhật `updated_at` mỗi khi sửa bản ghi.
  - `favorites`: thêm `UNIQUE(user_key, item_type, item_id)` và `CHECK (item_type IN ('character','episode','activity'))`. Trước khi thêm ràng buộc thì xóa các bản ghi trùng.
  - `ALTER TABLE ... ENABLE ROW LEVEL SECURITY` cho cả 5 bảng.
- `backend/seeds/dev.sql`: dữ liệu mẫu (có nhân vật dùng `image_url = '/images/characters/character-1.png'`). Chạy bằng tay, không nằm trong migration.

## 5. Backend

### 5.1 Cấu trúc
```text
backend/
├── Cargo.toml
├── vercel.json
├── api/index.rs            # Vercel entry: build pool, build_app(), chuyển request
├── migrations/
├── seeds/dev.sql
├── tests/                  # test tích hợp
└── src/
    ├── main.rs             # entry chạy trên máy: đọc .env, bind cổng PORT (mặc định 8080)
    ├── lib.rs              # pub fn build_app(state) -> Router
    ├── config.rs           # Config::from_env(): đọc và kiểm tra env ở một chỗ
    ├── db.rs               # pub fn lazy_pool(&str) -> Result<PgPool> (statement cache 0, max_connections nhỏ, kết nối lười)
    ├── state.rs            # AppState { pool }
    ├── error.rs            # AppError + IntoResponse
    └── features/
        ├── mod.rs
        ├── health.rs
        └── characters/
            ├── mod.rs      # pub fn routes() -> Router<AppState>
            ├── model.rs    # struct Character: FromRow + Serialize
            └── repo.rs     # các hàm SQL
```

### 5.2 Quy ước (khuôn cho mọi tính năng)
- Toàn bộ route nằm dưới `/api`. `lib.rs` gộp router con bằng `.merge(features::x::routes())`, nên **thêm tính năng chỉ là thêm một dòng**.
- Phản hồi thành công: list trả `{"data":[...]}`, một bản ghi trả `{"data":{...}}`.
- Phản hồi lỗi: `{"error":{"code":"not_found|bad_request|conflict|internal","message":"..."}}`.
- Viết SQL tường minh với struct có kiểu, không dùng `row_to_json` và không ghép tên bảng bằng `format!`.
- Truy vấn qua Supabase Transaction Pooler (6543): mọi query gọi `.persistent(false)` và chạy trong transaction (`pool.begin()` … `commit()`); `db::ping` dùng cho health. Test hồi quy: `tests/pooler.rs` chạy qua pgbouncer chế độ transaction (Docker, cổng 54330).
- `main.rs` và `api/index.rs` chỉ là lớp vỏ mỏng, cùng gọi `config`, `db::connect` và `build_app`.
- Phiên bản crate: axum 0.8 + `vercel_runtime` 2.4 (feature `axum`, runtime Rust chính thức của Vercel; runtime cộng đồng `vercel-rust` đã ngừng hỗ trợ). Path param dùng cú pháp `{slug}`.

### 5.3 Endpoint trong phạm vi
| Method | Path | Trả về |
|---|---|---|
| GET | `/api/health` | `200 {"status":"ok","db":"connected"}`, hoặc `503 {"status":"error","reason":...}` khi thiếu cấu hình hay không kết nối được DB |
| GET | `/api/characters` | `{"data":[Character]}`, chỉ gồm bản ghi `is_published = true`, sắp xếp theo `sort_order, name` |
| GET | `/api/characters/{slug}` | `{"data":Character}`, hoặc 404 |

`Character`: `id, slug, name, role, bio, image_url, sort_order, created_at, updated_at`.

### 5.4 Xử lý lỗi
- `AppError::{NotFound, BadRequest(msg), Conflict(msg), Internal(anyhow/sqlx error)}`.
- `Internal` ghi log chi tiết qua `tracing`, còn client chỉ nhận `"Something went wrong"`.
- Chạy trên máy mà thiếu biến môi trường thì dừng ngay với thông báo rõ ràng. Trên Vercel, nếu không đọc được cấu hình hoặc không tạo được pool, `api/index.rs` không làm sập function mà trả `503` JSON (`{"status":"error","reason":...}`) cho mọi request, và thử khởi tạo lại ở request kế tiếp.

## 6. Frontend

### 6.1 Cấu trúc
```text
frontend/src/
├── config/site.ts           # name: "Bluekey", nav: [{label, href}]
├── app/
│   ├── globals.css          # @theme: màu, font, bo góc (nền trắng)
│   ├── layout.tsx           # font, Header, Footer, metadata
│   ├── page.tsx             # Banner + lưới nhân vật
│   ├── error.tsx
│   └── not-found.tsx
├── components/
│   ├── layout/Header.tsx, Footer.tsx
│   ├── ui/Container.tsx, Card.tsx, Button.tsx, SectionTitle.tsx, SmartImage.tsx
│   └── characters/CharacterCard.tsx, CharacterGrid.tsx
└── lib/api/
    ├── server.ts            # apiGet<T>(); ApiError; chỉ dùng phía server (API_URL)
    ├── types.ts             # ApiData<T>, ApiErrorBody, Character
    └── characters.ts        # getCharacters()
```

### 6.2 Quy ước
- Mỗi tính năng có: một file trong `lib/api/`, một thư mục `components/<feature>/` và một route trong `app/`. Thêm vào menu bằng một dòng trong `site.ts`.
- `SmartImage` nhận URL tuyệt đối (Supabase) hoặc đường dẫn `/images/...`, và hiện placeholder khi rỗng hoặc lỗi.
- `next.config.ts`: giữ `images.remotePatterns` cho `**.supabase.co/storage/v1/object/public/media/**`, thêm `rewrites`. **Phải bảo đảm Tailwind vẫn được xử lý** (khôi phục loader `@tailwindcss/turbopack` hoặc thêm cấu hình PostCSS), kiểm tra bằng `npm run build`.
- Đọc tài liệu Next.js 16 trong `node_modules/next/dist/docs/` trước khi viết code (theo `frontend/AGENTS.md`).
- Danh sách rỗng hiện trạng thái trống, lỗi API thì hiện `error.tsx` kèm nút "Try again".

## 7. Dọn repo (làm trước)
- `.gitignore`: bỏ ký tự BOM ở đầu file. Bảo đảm `.env`, `.env.*` và `backend/target/` vẫn bị bỏ qua.
- Chuyển `backend/src/lib/api.ts` sang `frontend/src/lib/api/` và viết lại theo 6.1.
- Đổi tên và chuyển ảnh theo 3.4.
- Các route episodes, activities, favorites, feedbacks trong bản nháp `lib.rs` hiện tại bị gỡ khỏi router. Chúng sẽ được viết lại theo khuôn 5.2 ở các phần sau.
- File hướng dẫn đã xóa và file báo cáo chưa track: **người dùng tự quyết** có commit hay không.

## 8. Kiểm thử
- BE (`cargo test`): test tích hợp dùng `build_app` + `oneshot`, mỗi test một database mới trên Postgres Docker (`TEST_DATABASE_URL`, mặc định `localhost:54329`); test không bao giờ dùng `DATABASE_URL`. Helper gọi API phía client (`/api/...`) sẽ thêm cùng tính năng đầu tiên cần nó (favorites). Các trường hợp:
  - `/api/health` trả 200.
  - `/api/characters` có `data` và loại bỏ bản ghi chưa publish.
  - `/api/characters/{slug}` trả 200 khi slug tồn tại và 404 khi không.
  - Route lạ trả 404 kèm JSON lỗi.
- FE: `npm run lint` và `npm run build` phải chạy qua.
- Sau mỗi lần deploy, kiểm tra bằng tay `/api/health` của BE và trang chủ của FE trên production.

## 9. Thứ tự thực hiện
1. Cài công cụ (3.1).
2. Dọn repo (7).
3. BE chạy trên máy: config, db, error, health.
4. Chạy migration `0001`, rồi `0002` (dùng cổng 5432), rồi seed.
5. **Deploy BE chỉ với `/api/health`. Đây là điểm chặn**: Rust chưa chạy được trên Vercel thì chưa đi tiếp.
6. Tính năng `characters` ở BE, rồi push và deploy.
7. FE: token, layout, trang chủ, rewrites, rồi deploy `bluey1-web` và gắn `API_URL`.
8. Đối chiếu tiêu chí hoàn thành (mục 10).

## 10. Tiêu chí hoàn thành
1. Trên máy: `cargo run` (cổng 8080) và `npm run dev` (cổng 3000) chạy được, trang chủ hiện logo, banner và nhân vật lấy từ DB.
2. Production: `https://<bluey1-api>/api/health` trả `{"status":"ok","db":"connected"}`, và trang chủ `bluey1-web` hiện nhân vật lấy từ Supabase thông qua BE.
3. `cargo test`, `npm run lint` và `npm run build` đều chạy qua.
