-- Dữ liệu mẫu cho DB local/dev. Chạy bằng tay SAU khi migrate:
--   psql "$DATABASE_URL" -f seeds/dev.sql   (hoặc dán vào Supabase SQL Editor)
-- Idempotent: ON CONFLICT (slug) DO NOTHING.
INSERT INTO characters (slug, name, role, bio, image_url, sort_order) VALUES
    ('character-1', 'Character One', 'Big sister', 'Loves games and making up new ones.', '/images/characters/character-1.png', 1),
    ('character-2', 'Character Two', 'Little sister', 'Small, brave and full of ideas.', NULL, 2),
    ('character-3', 'Character Three', 'Dad', 'Always ready to play along.', NULL, 3)
ON CONFLICT (slug) DO NOTHING;

INSERT INTO episodes (slug, title, season, episode_number, description, video_url, sort_order) VALUES
    ('episode-one', 'Episode One', 1, 1, 'A backyard full of games.', 'https://www.youtube.com/watch?v=79kAGBWc18w', 1),
    ('episode-two', 'Episode Two', 1, 2, 'A rainy day indoors.', NULL, 2),
    ('episode-three', 'Episode Three', 2, 1, 'A trip to the beach.', 'https://youtu.be/79kAGBWc18w', 3)
ON CONFLICT (slug) DO NOTHING;

INSERT INTO activities (slug, title, category, description, file_url, preview_url, sort_order) VALUES
    ('activity-one', 'Activity One', 'Colouring', 'A colouring page to print.', 'https://example.com/activity-one.pdf', NULL, 1),
    ('activity-two', 'Activity Two', 'Crafts', 'A simple paper craft.', NULL, NULL, 2),
    ('activity-three', 'Activity Three', 'Games', 'A game for two players.', 'https://example.com/activity-three.pdf', NULL, 3)
ON CONFLICT (slug) DO NOTHING;
