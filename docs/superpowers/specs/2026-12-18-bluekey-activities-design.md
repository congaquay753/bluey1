# Bluekey — Thiết kế tính năng Activities (Phase 1, tính năng 3)

- **Ngày:** 2026-12-18
- **Phạm vi:**
  - API danh sách activity (lọc theo category), danh sách category và chi tiết.
  - Trang `/activities` có bộ lọc category.
  - Trang `/activities/[slug]` có ảnh xem trước và nút tải file.
  - Tách component lọc dùng chung `FilterLinks` và cho `SeasonFilter` của episodes dùng lại.
- **Ngoài phạm vi:**
  - Ép tải file (`?download=`), xem PDF ngay trong trang.
  - Bảng `categories` riêng, phân trang, tìm kiếm.
  - Khối activities trên trang chủ.
  - Favorites, tính năng 4.
- **Nền tảng:** làm theo khuôn và quy tắc của `2026-12-17-bluekey-skeleton-design.md` và `2026-12-17-bluekey-episodes-design.md`. Nhắc lại **quy tắc pooler**: mọi query dùng `.persistent(false)` và chạy trong `pool.begin()` … `tx.commit()`.

## 1. Dữ liệu

Bảng `activities` đã có đủ cột, **không cần migration mới**:

| Cột | Kiểu | Ghi chú |
|---|---|---|
| `id` | uuid | |
| `slug` | text NOT NULL UNIQUE | |
| `title` | text NOT NULL | |
| `category` | text NULL | Gõ tự do, ví dụ `Colouring`, `Crafts` |
| `description` | text NULL | |
| `file_url` | text NULL | File để tải: PDF hoặc ảnh, thường để trên Supabase Storage `media` |
| `preview_url` | text NULL | Ảnh xem trước: Supabase Storage `media` hoặc `/images/...` |
| `sort_order` | integer NOT NULL | Mặc định 0 |
| `is_published` | boolean NOT NULL | Mặc định true |
| `created_at`, `updated_at` | timestamptz | |

**Cập nhật dữ liệu production** (đã được người dùng duyệt). Người dùng tự chạy trong Supabase SQL Editor; trước khi sửa thì backup bằng `SELECT`:

| slug cũ | slug mới | title mới | preview_url |
|---|---|---|---|
| `h-nh-n-n-bluey` | `bluey-wallpaper` | `Bluey Wallpaper` | NULL |
| `t-m-u-gia-nh-heeler` | `heeler-family-colouring` | `Heeler Family Colouring` | NULL |

`file_url` và `category` giữ nguyên. Lý do sửa: `preview_url` hiện trỏ tới `placehold.co`, mà host này không có trong `images.remotePatterns`; còn slug cũ bị hỏng vì dấu tiếng Việt.

## 2. Backend

### 2.1 Endpoint

| Method | Path | Kết quả |
|---|---|---|
| GET | `/api/activities` | `{"data":[Activity]}` gồm mọi activity đã publish, `ORDER BY sort_order, title` |
| GET | `/api/activities?category=<text>` | Chỉ các activity đã publish thuộc category đó, cùng thứ tự |
| GET | `/api/activities/categories` | `{"data":["Coloring","Wallpaper",…]}` |
| GET | `/api/activities/{slug}` | `{"data":Activity}` nếu có activity đã publish với slug này, ngược lại 404 `not_found` |

**Quy tắc `category`:**
- **Khi lọc:** so khớp `lower(btrim(category)) = lower(btrim($1))`, tức là bỏ khoảng trắng ở hai đầu và không phân biệt hoa thường.
- **Tham số:** đọc từ `Query` dưới dạng `Option<String>`.
  - Không có tham số: trả tất cả.
  - Có nhưng rỗng hoặc chỉ có khoảng trắng: trả 400 `bad_request`, message đúng `"category must not be empty"`.
  - Category không khớp activity nào: trả `{"data":[]}`.
- **`/categories`:**
  - Gộp các cách viết khác hoa thường thành một mục, chỉ tính activity đã publish, bỏ category NULL hoặc rỗng.
  - Mỗi nhóm hiển thị bằng `min(btrim(category) COLLATE "C")`: so theo byte nên chữ hoa đứng trước, kết quả giống nhau trên mọi DB. Danh sách sắp theo `lower(...)` tăng dần.
  - SQL: `SELECT min(btrim(category) COLLATE "C") FROM activities WHERE is_published AND btrim(coalesce(category, '')) <> '' GROUP BY lower(btrim(category)) ORDER BY lower(btrim(category))`.
- **Thứ tự route:** `/activities/categories` khai báo trước `/activities/{slug}`, nên slug `categories` không dùng được.

### 2.2 JSON `Activity`

`id, slug, title, category, description, file_url, preview_url, sort_order, created_at, updated_at`: giá trị đúng như trong DB, không có trường tính thêm. Chỉ dùng **một struct** `Activity` (`FromRow` + `Serialize`), giống `Character`.

### 2.3 File

```text
backend/src/features/activities/
├── mod.rs    # routes(): list (Query category), categories, show; parse_category
├── model.rs  # Activity
└── repo.rs   # list_published(pool, Option<&str>), list_categories(pool), find_published_by_slug(pool, &str); theo quy tắc pooler
```

`features/mod.rs` thêm `pub mod activities;`, `lib.rs` thêm `.merge(features::activities::routes())`. Thêm 3 activity mẫu vào `seeds/dev.sql` (ON CONFLICT (slug) DO NOTHING).

## 3. Frontend

### 3.1 Component lọc dùng chung

`frontend/src/components/ui/FilterLinks.tsx`:
- Props: `{ ariaLabel: string; items: { label: string; href: string; isActive: boolean }[] }`.
- Hiển thị `<nav aria-label>` gồm `<ul>` các `Link`. Mục đang chọn có `aria-current="page"`.
- Class giữ nguyên như `SeasonFilter` hiện tại, nên giao diện không đổi.

`SeasonFilter` sửa lại để chỉ tạo `items`, rồi render `<FilterLinks ariaLabel="Filter by season" …>`. HTML của `/episodes` phải giữ nguyên.

### 3.2 File

```text
frontend/src/lib/api/types.ts                     # + type Activity (khớp 2.2)
frontend/src/lib/api/activities.ts                # getActivities(category?), getCategories(), getActivity(slug) (react cache; null khi ApiError "not_found")
frontend/src/components/activities/
├── format.ts          # parseCategory(raw: string | string[] | undefined): string | undefined (trim; rỗng/mảng → undefined)
├── ActivityCard.tsx   # SmartImage 4:3 object-contain trên bg-brand-cream + nhãn category + tiêu đề; link /activities/<slug>
├── ActivityGrid.tsx   # lưới responsive; khi rỗng hiện emptyMessage truyền vào
└── CategoryFilter.tsx # "All" + từng category; href /activities?category=<encodeURIComponent>; active so không phân biệt hoa thường
frontend/src/app/activities/page.tsx
frontend/src/app/activities/[slug]/page.tsx
frontend/src/config/site.ts                       # nav + { label: "Activities", href: "/activities" }
```

`next.config.ts` không sửa: `preview_url` phải là ảnh Supabase Storage `media` hoặc `/images/...`. `file_url` chỉ là link nên đặt ở đâu cũng được.

### 3.3 `/activities`

- Đọc `searchParams.category` qua `parseCategory`. Kết quả `undefined` nghĩa là không lọc và không gửi tham số lên backend.
- Gọi song song `getCategories()` và `getActivities(category)`.
- Bố cục: h1 "Activities", `CategoryFilter`, `ActivityGrid`.
- Khi không có activity:
  - Đang lọc: "No activities in this category yet."
  - Không lọc: "No activities yet."

### 3.4 `/activities/[slug]`

- `getActivity(slug)` trả `null` thì gọi `notFound()`.
- Nội dung:
  - Link "← All activities".
  - Nhãn category (nếu có).
  - h1 tiêu đề.
  - Ảnh xem trước lớn: `SmartImage`, `object-contain`, nền `bg-brand-cream`, khung 4:3 trong cột `max-w-4xl`.
  - Mô tả.
- Nút tải:
  - Có `file_url`: link "Download ↗" (`target="_blank" rel="noopener noreferrer"`), cùng class với nút "Watch video ↗".
  - Không có: ô chữ "Download coming soon".
- `generateMetadata` trả `{ title }`. Template sẵn có cho ra `<title> | Bluekey`.

## 4. Xử lý lỗi

| Tình huống | Kết quả |
|---|---|
| Gọi API với `category` rỗng | 400 `bad_request` |
| Slug lạ hoặc chưa publish | API trả 404, trang web hiện `not-found.tsx` |
| Lỗi DB hoặc mạng | API trả 500 `internal`, trang web hiện `error.tsx` |
| Ảnh xem trước NULL hoặc hỏng | `SmartImage` dùng placeholder |
| Không có `file_url` | Hiện "Download coming soon" |

## 5. Kiểm thử

**Quy ước môi trường (người dùng chọn):**
- Không chạy web ở local.
- Docker chỉ dùng cho test tích hợp backend. Controller bật Docker trước khi chạy test và tắt ngay sau khi chạy xong.
- Dữ liệu production do người dùng chạy SQL trong Supabase SQL Editor.

**Backend:**
- `tests/activities.rs`:
  - Thứ tự `sort_order, title`; ẩn activity chưa publish.
  - Lọc không phân biệt hoa thường và khoảng trắng: `?category=crafts`, `?category=%20Crafts%20`.
  - Category lạ trả `[]`.
  - `?category=` và `?category=%20%20` trả 400 với đúng message.
  - `/categories`:
    - Gộp `Crafts`/`crafts` thành một mục, sắp theo chữ cái.
    - Bỏ NULL và rỗng.
    - Bỏ category chỉ có activity chưa publish.
  - `/{slug}` trả đúng activity; slug lạ hoặc chưa publish trả 404.
- `tests/pooler.rs`: thêm `/api/activities`, `/api/activities?category=…`, `/api/activities/categories`, `/api/activities/<slug>`.
- `cargo clippy --all-targets -- -D warnings` và `cargo fmt --check` phải sạch.

**Frontend:** `npm run lint` và `npm run build`; trong danh sách route phải có `ƒ /activities` và `ƒ /activities/[slug]`.

**Production (curl sau deploy):**
- API: các endpoint ở 2.1, `?category=coloring` (chữ thường) và `?category=` trả 400.
- Web:
  - `/activities`, `/activities?category=Coloring`, `/activities/bluey-wallpaper` (có nút Download), `/activities/khong-co` (404).
  - `/episodes` vẫn có bộ lọc mùa với `aria-current` như trước.
  - 30 request đồng thời tới `/activities` đều trả 200.

## 6. Triển khai

**Hỏi người dùng trước mỗi lần `git push`.**

1. **Backend:** code và test (bật Docker, chạy test, tắt Docker), hỏi rồi push, sau đó kiểm tra API trên production.
2. **Dữ liệu:**
   - Đưa người dùng câu SQL backup (`SELECT … FROM activities`) và câu `UPDATE` ở mục 1.
   - Người dùng chạy và báo lại.
   - Controller kiểm tra `/api/activities` thấy slug mới và `preview_url` là null.
3. **Frontend:** code, lint và build, hỏi rồi push, sau đó kiểm tra production như mục 5.
