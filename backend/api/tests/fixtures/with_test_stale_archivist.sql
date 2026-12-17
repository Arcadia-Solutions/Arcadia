-- user 104 archives torrent 2 since two days, but never announced it: their agent is stopped
INSERT INTO archive_container_torrents (container_id, torrent_id, assigned_at) VALUES (4, 2, NOW() - INTERVAL '2 days');
