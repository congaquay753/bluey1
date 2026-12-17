-- Dữ liệu mẫu cho DB local/dev. Chạy bằng tay SAU khi migrate:
--   psql "$DATABASE_URL" -f seeds/dev.sql   (hoặc dán vào Supabase SQL Editor)
-- Idempotent: ON CONFLICT (slug) DO NOTHING.
INSERT INTO characters (slug, name, role, bio, image_url, sort_order) VALUES
    ('character-1', 'Character One', 'Big sister', 'Loves games and making up new ones.', '/images/characters/character-1.png', 1),
    ('character-2', 'Character Two', 'Little sister', 'Small, brave and full of ideas.', NULL, 2),
    ('character-3', 'Character Three', 'Dad', 'Always ready to play along.', NULL, 3)
ON CONFLICT (slug) DO NOTHING;
