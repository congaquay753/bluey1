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
