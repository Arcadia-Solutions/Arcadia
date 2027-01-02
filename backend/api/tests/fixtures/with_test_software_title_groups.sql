-- 30 to 33 are software, the first two created by user 100, and 34 is a movie
INSERT INTO title_groups (id, name, name_aliases, created_by_id, description, platform, original_release_date, covers, external_links, trailers, category, content_type, screenshots)
VALUES
  (30, 'Some Game', '{}', 100, 'The game on Windows', 'Windows', '2001-01-01', '{}', '{https://example.com/windows}', '{}', 'Game', 'software', '{}'),
  (31, 'Some Game', '{}', 100, 'The game on Linux', 'Linux', '2001-01-01', '{}', '{https://example.com/linux}', '{}', 'Game', 'software', '{}'),
  (32, 'Some Game', '{}', 1, 'The game on MacOS', 'MacOS', '2001-01-01', '{}', '{}', '{}', 'Game', 'software', '{}'),
  (33, 'Another Game', '{}', 1, 'Another game', 'MacOS', '2001-01-01', '{}', '{}', '{}', 'Game', 'software', '{}'),
  (34, 'Some Movie', '{}', 1, 'The movie of the game', NULL, '2001-01-01', '{}', '{}', '{}', 'FeatureFilm', 'movie', '{}');
