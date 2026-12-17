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

        -- Điền slug cho bản ghi cũ; trùng thì giữ bản cũ nhất, các bản sau thêm hậu tố -<8 ký tự đầu của id>; rỗng thì dùng 'item'.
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
            SET slug = CASE WHEN base.n = 1 THEN base.s ELSE base.s || '-' || left(base.id::text, 8) END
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
