# Bluekey — Thiết kế tính năng Episodes (Phase 1, tính năng 2)

- **Ngày:** 2026-12-17
- **Phạm vi:** Thư viện tập phim. Gồm API đọc danh sách, danh sách mùa và chi tiết tập; trang `/episodes` có bộ lọc mùa; trang `/episodes/[slug]` nhúng video YouTube.
- **Ngoài phạm vi:**
  - Khối "Latest episodes" trên trang chủ.
  - Phân trang và tìm kiếm.
  - Trang quản trị.
  - Favorites, tính năng 4 (có spec riêng).
- **Nền tảng:** làm theo khuôn và các quy tắc trong `2026-12-17-bluekey-skeleton-design.md`. Nhắc lại riêng **quy tắc pooler**: mọi query dùng `.persistent(false)` và chạy trong `pool.begin()` … `tx.commit()`.

## 1. Dữ liệu

Bảng `episodes` đã có sẵn, **không cần migration mới**:

| Cột | Kiểu | Ghi chú |
|---|---|---|
| `id` | uuid | |
| `slug` | text NOT NULL UNIQUE | |
| `title` | text NOT NULL | |
| `season` | integer NOT NULL | mặc định 1 |
| `episode_number` | integer **NULL được** | |
| `description` | text NULL | |
| `video_url` | text NULL | |
| `thumbnail_url` | text NULL | |
| `sort_order` | integer NOT NULL | mặc định 0 |
| `is_published` | boolean NOT NULL | mặc định true |
| `created_at` | timestamptz | |
| `updated_at` | timestamptz | |

**Cập nhật dữ liệu production** (đã chốt): cả 2 tập hiện có (`keepy-uppy` S1E1 và `grannies` S1E28) được sửa như sau.
- `video_url = 'https://www.youtube.com/watch?v=79kAGBWc18w&list=RD79kAGBWc18w'`
- `thumbnail_url = NULL`

Trước khi `UPDATE`, lưu 2 dòng hiện tại ra file backup. Phải hỏi người dùng trước khi chạy.

## 2. Backend

### 2.1 Endpoint

| Method | Path | Kết quả |
|---|---|---|
| GET | `/api/episodes` | `{"data":[Episode]}`: tất cả tập đã publish |
| GET | `/api/episodes?season=<n>` | Chỉ các tập đã publish thuộc mùa `n` |
| GET | `/api/episodes/seasons` | `{"data":[1,2,…]}`: các mùa riêng biệt có ít nhất một tập đã publish, sắp tăng dần |
| GET | `/api/episodes/{slug}` | `{"data":Episode}` nếu có tập đã publish mang slug này, không thì 404 `not_found` |

- **Thứ tự** (danh sách và kết quả lọc): `ORDER BY season, episode_number, sort_order, title`. Tập có `episode_number` NULL đứng cuối mùa: Postgres sắp tăng dần thì mặc định đặt NULL cuối, không cần ghi gì thêm.
- **`season`:**
  - Lấy từ `Query` dưới dạng `Option<String>`, rồi tự parse sang `i32`. Không để Axum parse, vì lỗi của Axum là text thuần, không theo vỏ JSON của dự án.
  - Không có tham số: trả tất cả.
  - Có tham số nhưng không phải số nguyên dương (rỗng, chữ, `0`, số âm, tràn `i32`): trả 400 `bad_request`, message `"season must be a positive integer"`.
  - Mùa hợp lệ nhưng không có tập: `{"data":[]}`.
- **`/episodes/seasons`** khai báo trước `/episodes/{slug}`. Axum ưu tiên đường dẫn cố định, nên `seasons` không bị hiểu nhầm thành slug.

### 2.2 JSON `Episode`

```json
{
  "id": "uuid", "slug": "keepy-uppy", "title": "Keepy Uppy",
  "season": 1, "episode_number": 1, "description": "…",
  "video_url": "https://www.youtube.com/watch?v=…",
  "youtube_id": "79kAGBWc18w",
  "thumbnail": "https://i.ytimg.com/vi/79kAGBWc18w/hqdefault.jpg",
  "sort_order": 0, "created_at": "…", "updated_at": "…"
}
```

- `youtube_id` = `youtube_id(video_url)`, hoặc `null`.
- `thumbnail` lấy theo thứ tự:
  1. `thumbnail_url` nếu có.
  2. Nếu không có mà có `youtube_id` thì dùng `https://i.ytimg.com/vi/<youtube_id>/hqdefault.jpg`.
  3. Không có cả hai thì `null`.
- `thumbnail_url` gốc **không** trả ra, client chỉ dùng `thumbnail`.

### 2.3 File

```text
backend/src/features/episodes/
├── mod.rs      # routes(): list (Query season), seasons, show
├── model.rs    # EpisodeRow (FromRow, khớp cột DB) và Episode (Serialize); impl From<EpisodeRow> for Episode
├── repo.rs     # list_published(pool, Option<i32>), list_seasons(pool), find_published_by_slug(pool, &str); theo quy tắc pooler
└── youtube.rs  # pub fn youtube_id(url: &str) -> Option<String> và unit test
```

`lib.rs` thêm một dòng `.merge(features::episodes::routes())`.

### 2.4 `youtube_id`

- **Nhận** các dạng sau, chấp nhận `http`/`https`, có hoặc không có `www.`, và tham số thừa như `&list=…`, `&t=…`, `?si=…`:
  - `youtube.com/watch?v=ID`
  - `m.youtube.com/watch?v=ID`
  - `youtu.be/ID`
  - `youtube.com/embed/ID`
  - `youtube-nocookie.com/embed/ID`
  - `youtube.com/shorts/ID`
- **ID hợp lệ:** đúng 11 ký tự thuộc `[A-Za-z0-9_-]`.
- **Trả `None`** cho mọi link khác: không phải YouTube, ID sai độ dài hoặc có ký tự lạ, thiếu `v=`.
- Chỉ dùng thư viện chuẩn, không thêm crate.

## 3. Frontend

### 3.1 File

```text
frontend/src/lib/api/types.ts        # + type Episode (khớp 2.2)
frontend/src/lib/api/episodes.ts     # getEpisodes(season?: number), getSeasons(), getEpisode(slug): Episode | null (null khi ApiError code "not_found")
frontend/src/components/episodes/
├── EpisodeCard.tsx                  # SmartImage 16:9 (thumbnail, fallback placeholder) + badge + tiêu đề; link /episodes/<slug>
├── EpisodeGrid.tsx                  # lưới responsive; khi rỗng hiện message được truyền vào
├── SeasonFilter.tsx                 # link "All" + "Season N"; mục đang chọn có aria-current="page"
└── YouTubeEmbed.tsx                 # iframe youtube-nocookie, server component
frontend/src/app/episodes/page.tsx
frontend/src/app/episodes/[slug]/page.tsx
frontend/src/config/site.ts          # nav + { label: "Episodes", href: "/episodes" }
frontend/next.config.ts              # remotePatterns + https://i.ytimg.com/vi/**
```

- Badge hiện `S<season> · E<episode_number>`, hoặc `S<season>` khi `episode_number` là null.
- Màu, font và bo góc chỉ dùng token sẵn có trong `globals.css`.

### 3.2 `/episodes`

- Server component. Đọc `searchParams.season` (Next 16: `searchParams` là Promise).
- **Parse ở frontend:** chỉ nhận chuỗi toàn chữ số và giá trị > 0. Không hợp lệ thì coi như không lọc ("All" được chọn), không gửi lên backend.
- Gọi song song `getSeasons()` và `getEpisodes(season)`.
- Khi rỗng:
  - Có lọc mùa: hiện "No episodes in this season yet."
  - Không lọc: hiện "No episodes yet."

### 3.3 `/episodes/[slug]`

- `getEpisode(slug)` trả `null` thì gọi `notFound()`.
- Hiện link "← All episodes", tiêu đề, nhãn `Season N · Episode M` (bỏ phần Episode khi null) và mô tả.
- Phần video:
  - Có `youtube_id`: `<YouTubeEmbed>` với `src="https://www.youtube-nocookie.com/embed/<id>"`, khung `aspect-video`, `title=<tiêu đề tập>`, `loading="lazy"`, `allowFullScreen`, `allow="accelerometer; autoplay; clipboard-write; encrypted-media; gyroscope; picture-in-picture; web-share"`, `referrerPolicy="strict-origin-when-cross-origin"`.
  - Không có `youtube_id` nhưng có `video_url`: nút "Watch video ↗" (`target="_blank" rel="noopener noreferrer"`).
  - Không có link nào: ô "Video coming soon".
- `generateMetadata` trả `{ title: <title> }`; template sẵn có trong `layout.tsx` (`%s | Bluekey`) cho ra tiêu đề tab `<title> | Bluekey`. Khi không tìm thấy tập thì dùng tiêu đề mặc định.

## 4. Xử lý lỗi

| Tình huống | Kết quả |
|---|---|
| API nhận `season` không hợp lệ | 400 `bad_request` |
| Slug không tồn tại hoặc chưa publish | API 404 → trang web hiện `not-found.tsx` |
| Lỗi DB hoặc mạng | API 500 `internal` (chi tiết chỉ ghi log) → trang web hiện `error.tsx` |
| Ảnh hỏng | `SmartImage` chuyển sang `/images/placeholder.svg` |
| Link video không phải YouTube | Nút link ngoài, không nhúng |

## 5. Kiểm thử

**Backend** (Postgres Docker qua `TEST_DATABASE_URL`, dùng helper trong `tests/common`):
- Unit test `youtube.rs`:
  - Từng dạng link hợp lệ ở 2.4, kể cả link của dữ liệu thật có `&list=`.
  - Domain khác, ID 10 hoặc 12 ký tự, ID có ký tự lạ, thiếu `v=`, chuỗi rỗng.
- `tests/episodes.rs`:
  - Danh sách đúng thứ tự, ẩn tập chưa publish, tập có `episode_number` NULL đứng cuối mùa.
  - `?season=2` chỉ trả mùa 2; mùa không có tập trả `[]`.
  - `?season=abc`, `0`, `-1` và rỗng đều trả 400 với `code = "bad_request"`.
  - `/seasons` chỉ gồm mùa có tập đã publish, sắp tăng dần.
  - `/{slug}` trả đúng tập; slug lạ và slug chưa publish trả 404.
  - Kiểm tra `thumbnail`: ưu tiên `thumbnail_url`; nếu trống thì lấy từ YouTube; trường hợp không có gì thì `null`. `youtube_id` đúng.
- `tests/pooler.rs`: thêm request `/api/episodes` qua pgbouncer.
- `cargo clippy --all-targets -- -D warnings` và `cargo fmt --check` phải sạch.

**Frontend** (chưa có framework test, không thêm):
- `npm run lint` và `npm run build`.
- Chạy local với backend local, mở bằng Edge headless để kiểm tra:
  - `/episodes`, `/episodes?season=1`, `/episodes?season=abc` (hiện tất cả).
  - `/episodes/<slug>`: có iframe `youtube-nocookie`.
  - `/episodes/khong-co`: hiện trang 404.

## 6. Triển khai

Mỗi bước xong là deploy ngay. **Hỏi người dùng trước mỗi lần `git push` và trước khi sửa dữ liệu Supabase.**

1. **Backend:**
   - Code và test, rồi push. Vercel tự deploy `bluey1-backend`.
   - Kiểm tra trên production: `/api/episodes`, `/api/episodes?season=1`, `/api/episodes/seasons`, `/api/episodes/<slug>`, `?season=abc` → 400.
   - Chạy 30 request đồng thời qua pooler 6543, tất cả phải trả 200.
2. **Dữ liệu:** backup 2 dòng, rồi `UPDATE` như mục 1. Kiểm tra lại API thấy `youtube_id` và `thumbnail`.
3. **Frontend:**
   - Code, rồi push. Vercel tự deploy `bluey1-web`.
   - Kiểm tra trên production: danh sách, bộ lọc, trang chi tiết phát được video, ảnh `i.ytimg.com` hiển thị, rewrite `/api/episodes` vẫn trả 200.
