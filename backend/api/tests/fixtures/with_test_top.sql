-- Tags, artists and recent snatches of the title groups 10 and 11 of with_test_torrent_stats
INSERT INTO title_group_tags (id, name, created_by_id) VALUES
(10, 'drama', 100),
(11, 'live', 100);

INSERT INTO title_group_applied_tags (title_group_id, tag_id, created_by_id) VALUES
(10, 10, 100),
(11, 10, 100),
(11, 11, 100);

-- two torrents of the title group 10 in the last day, and one of the title group 11 three days ago
INSERT INTO torrent_activities (torrent_id, user_id, completed_at) VALUES
(10, 102, NOW() - INTERVAL '1 hour'),
(11, 102, NOW() - INTERVAL '2 hours'),
(12, 102, NOW() - INTERVAL '3 days');

UPDATE torrents SET times_completed = 4 WHERE id = 10;
UPDATE torrents SET times_completed = 3 WHERE id = 11;
UPDATE torrents SET times_completed = 9 WHERE id = 12;
UPDATE torrents SET times_completed = 50 WHERE id = 13;

INSERT INTO artists (id, name, description, pictures, created_by_id) VALUES
(20, 'Top Artist A', '', '{}', 100),
(21, 'Top Artist B', '', '{https://example.com/b.jpg,https://example.com/c.jpg}', 100);

INSERT INTO affiliated_artists (title_group_id, artist_id, roles, created_by_id) VALUES
(10, 20, '{main,composer}', 100),
(11, 20, '{main}', 100),
(11, 21, '{main}', 100);

-- only title groups of the same content type can be merged
UPDATE title_groups SET content_type = 'movie', category = 'FeatureFilm' WHERE id = 11;
