# Hướng dẫn thực hiện Phase 1 (5 ngày): Website phong cách Bluey.tv

Tài liệu này tổng hợp lộ trình từng bước dành cho Intern mới bắt đầu để xây dựng và triển khai Phase 1 của website lấy cảm hứng từ [bluey.tv](https://www.bluey.tv/).

## 1. Tech Stack & Kiến trúc hệ thống

* **Frontend (FE):** TypeScript, Next.js (App Router), Tailwind CSS $\rightarrow$ Deploy lên **Vercel**.
* **Backend (BE):** Rust, Axum, SQLx $\rightarrow$ Deploy lên **Vercel** (Serverless Function).
* **Database (DB):** PostgreSQL trên **Supabase**.
* **Nguyên tắc triển khai:** Hoàn thiện tính năng nào (cả API + giao diện) thì đẩy code lên Git và kiểm tra bản deploy trên Vercel ngay tính năng đó.

---

## 2. Chốt 5 tính năng cơ bản cho Phase 1

5 tính năng được chọn lọc để bao quát đủ luồng đọc/ghi dữ liệu (**CRUD**) mà vẫn vừa sức trong 5 ngày:

1. **Trang chủ & Danh sách nhân vật / khu vực (`GET /api/characters`):**
   * Hiển thị lưới thẻ nhân vật hoặc các khu vực khám phá.
   * Bấm vào từng thẻ để xem thông tin chi tiết.
2. **Thư viện clip / tập phim (`GET /api/episodes`):**
   * Hiển thị danh sách tập phim/clip kèm ảnh thumbnail, mô tả, link video/embed.
   * Hỗ trợ lọc cơ bản theo mùa hoặc chủ đề.
3. **Kho hoạt động & tải về (`GET /api/activities`):**
   * Danh sách tài liệu/hoạt động (tranh tô màu, thủ công DIY, hình nền).
   * Có nút xem chi tiết hoặc tải file/mở link tài nguyên.
4. **Danh sách yêu thích (`GET`, `POST`, `DELETE /api/favorites`):**
   * Cho phép người dùng lưu hoặc bỏ lưu nhân vật/tập phim yêu thích.
   * Dữ liệu lưu trực tiếp xuống PostgreSQL trên Supabase.
5. **Gửi góp ý / câu hỏi (`POST /api/feedback`):**
   * Form nhập tên, email và nội dung góp ý, gửi từ FE qua BE và lưu vào DB.

---

## 3. Thiết lập hạ tầng (Supabase & Vercel)

### Bước A: Dựng PostgreSQL trên Supabase
1. Đăng ký/đăng nhập **Supabase** và tạo project mới (chọn region gần Việt Nam như *Singapore* để tối ưu tốc độ).
2. Vào **Project Settings $\rightarrow$ Database** để lấy **Connection String**.
   * *Lưu ý cho Serverless:* Ưu tiên dùng **Transaction Pooler** (thường dùng cổng `6543`) và bật `sslmode=require` để tránh tràn kết nối khi các instance serverless bật/tắt liên tục.
3. Mở **SQL Editor** trên Supabase để tạo sẵn 5 bảng: `characters`, `episodes`, `activities`, `favorites`, `feedback` và thêm dữ liệu mẫu (seed data).

### Bước B: Chuẩn bị Vercel cho FE và BE
1. Cài đặt Vercel CLI (`npm i -g vercel`) và đăng nhập (`vercel login`), hoặc kết nối trực tiếp tài khoản GitHub với dashboard của Vercel.
2. **Cấu hình BE Rust (Axum) trên Vercel Serverless:**
   * Sử dụng runtime Rust cho Vercel (`vercel_runtime` tích hợp với `axum`) và khai báo điều hướng trong file `vercel.json`.
   * Giới hạn số lượng kết nối trong `PgPoolOptions` ở mức nhỏ (ví dụ `max_connections(2)` đến `5`) để phù hợp môi trường serverless.
   * Không lưu file upload lên ổ đĩa cục bộ của server; chỉ lưu đường dẫn ảnh/video hoặc dùng Supabase Storage.
3. **Cấu hình FE Next.js trên Vercel:**
   * Đẩy source code Next.js lên GitHub và import vào Vercel.
   * Khai báo biến môi trường `NEXT_PUBLIC_API_URL` trỏ tới domain của BE trên Vercel.

---

## 4. Cấu trúc Base Code đề xuất

Nên tách riêng 2 thư mục (hoặc 2 repository) `backend` và `frontend` để quản lý biến môi trường và deploy độc lập.

### Backend (`backend/` - Rust + Axum + SQLx)
```text
backend/
├── Cargo.toml          # Khai báo axum, tokio, sqlx, serde, tower-http, dotenvy, vercel_runtime
├── vercel.json         # Cấu hình route chuyển toàn bộ request về handler Rust
├── .env                # DATABASE_URL=... (không commit file này lên Git)
└── src/
    ├── main.rs         # Khởi tạo Router, PgPool, CorsLayer, endpoint GET /health
    ├── db.rs           # Hàm khởi tạo kết nối PostgreSQL qua SQLx
    ├── models/         # Các struct ánh xạ bảng DB (Serialize, Deserialize, sqlx::FromRow)
    └── routes/         # Các handler API cho 5 tính năng
```

### Frontend (`frontend/` - Next.js + TypeScript + Tailwind CSS)
```text
frontend/
├── .env.local          # NEXT_PUBLIC_API_URL=http://localhost:8080
├── src/
│   ├── app/
│   │   ├── layout.tsx  # Navbar, Footer dùng chung
│   │   ├── page.tsx    # Trang chủ + Danh sách nhân vật
│   │   ├── episodes/   # Trang thư viện tập phim
│   │   ├── activities/ # Trang hoạt động tải về
│   │   ├── favorites/  # Trang danh sách yêu thích
│   │   └── feedback/   # Trang gửi góp ý
│   ├── components/     # Các UI component tái sử dụng (Card, Filter, Navbar...)
│   └── lib/
│       └── api.ts      # Hàm gọi fetch tới NEXT_PUBLIC_API_URL
```

---

## 5. Lộ trình thực hiện chi tiết trong 5 ngày

| Ngày | Mục tiêu chính | Công việc cụ thể & Mốc Deploy |
| :--- | :--- | :--- |
| **Ngày 1** | Chốt phạm vi & Dựng DB | - Chốt giao diện cơ bản và dữ liệu cho 5 tính năng.<br>- Tạo project Supabase, viết SQL tạo 5 bảng.<br>- Khởi tạo khung project Rust (Axum) và Next.js (Tailwind). |
| **Ngày 2** | Base Code & Deploy khung | - Viết endpoint `GET /health` trên Axum, kết nối thử với Supabase.<br>- Cấu hình CORS trên Axum.<br>- **Deploy lần 1:** Đưa cả FE và BE lên Vercel, cấu hình biến môi trường (`DATABASE_URL`, `NEXT_PUBLIC_API_URL`) và kiểm tra kết nối. |
| **Ngày 3** | Tính năng 1 & 2 + Deploy | - Code API & UI cho **Nhân vật** (`GET /api/characters`) $\rightarrow$ **Push & Deploy**.<br>- Code API & UI cho **Tập phim/Clip** (`GET /api/episodes`) $\rightarrow$ **Push & Deploy**. |
| **Ngày 4** | Tính năng 3 & 4 + Deploy | - Code API & UI cho **Kho hoạt động** (`GET /api/activities`) $\rightarrow$ **Push & Deploy**.<br>- Code API & UI cho **Yêu thích** (`GET/POST/DELETE /api/favorites`) $\rightarrow$ **Push & Deploy**. |
| **Ngày 5** | Tính năng 5 & Hoàn thiện | - Code API & UI cho **Góp ý** (`POST /api/feedback`) $\rightarrow$ **Push & Deploy**.<br>- Test toàn bộ 5 tính năng trên môi trường production (Vercel), sửa lỗi UI/responsive và chuẩn bị demo. |

---

## 6. Checklist tránh lỗi phổ biến cho người mới

* [ ] **Ưu tiên luồng chạy trước giao diện:** Đảm bảo FE gọi được API, BE đọc/ghi được Supabase và deploy thành công trước khi dành thời gian làm đẹp CSS.
* [ ] **Cấu hình CORS đầy đủ:** Bật `CorsLayer` trong Axum cho phép các method (`GET`, `POST`, `DELETE`, `OPTIONS`) và header `Content-Type` từ domain của FE.
* [ ] **Kiểm tra biến môi trường trên Vercel:** Sau khi thêm hoặc sửa `DATABASE_URL` (ở BE) hay `NEXT_PUBLIC_API_URL` (ở FE) trên dashboard Vercel, bắt buộc phải **Redeploy** thì biến mới có hiệu lực.
* [ ] **Bảo mật thông tin kết nối:** Thêm `.env` và `.env.local` vào `.gitignore` để không đẩy mật khẩu database lên GitHub công khai.