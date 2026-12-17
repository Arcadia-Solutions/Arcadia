-- containers of users 100, 101, 103 and 104, big enough for any test torrent.
-- Torrent 1 is kept by 2 users: user 101 has two peers since their ip changed, user 106 seeds it,
-- and user 102 stopped announcing. User 100 downloads it, so they're shown as its archivist once
-- assigned. Torrent 2 is only seeded by user 105.
INSERT INTO archive_containers (id, user_id, name, max_size)
VALUES
    (1, 100, 'tank', 1000000000000),
    (2, 101, 'vault', 1000000000000),
    (3, 103, 'crate', 1000000000000),
    (4, 104, 'shelf', 1000000000000);
UPDATE torrents SET seeders = 4 WHERE id = 1;
UPDATE torrents SET seeders = 1 WHERE id = 2;
INSERT INTO torrent_activities (torrent_id, user_id, last_seen_seeding_at) VALUES (1, 101, NOW());
INSERT INTO peers (peer_id, ip, port, agent, uploaded, downloaded, "left", seeder, torrent_id, user_id, active, updated_at)
VALUES
    (E'\\x0102030405060708091011121314151617181920', '192.168.1.100', 6881, 'qBittorrent/4.5.0', 0, 0, 1000, false, 1, 100, true, NOW() AT TIME ZONE 'UTC'),
    (E'\\x2122232425262728293031323334353637383940', '192.168.1.101', 6881, 'qBittorrent/4.5.0', 0, 0, 0, true, 1, 101, true, NOW() AT TIME ZONE 'UTC'),
    (E'\\x2122232425262728293031323334353637383941', '192.168.1.201', 6881, 'qBittorrent/4.5.0', 0, 0, 0, true, 1, 101, true, NOW() AT TIME ZONE 'UTC'),
    (E'\\x4142434445464748495051525354555657585960', '192.168.1.102', 6881, 'qBittorrent/4.5.0', 0, 0, 0, true, 1, 102, true, (NOW() AT TIME ZONE 'UTC') - INTERVAL '3 hours'),
    (E'\\x6162636465666768697071727374757677787980', '192.168.1.106', 6881, 'qBittorrent/4.5.0', 0, 0, 0, true, 1, 106, true, NOW() AT TIME ZONE 'UTC'),
    (E'\\x8182838485868788899091929394959697989900', '192.168.1.105', 6881, 'qBittorrent/4.5.0', 0, 0, 0, true, 2, 105, true, NOW() AT TIME ZONE 'UTC');
