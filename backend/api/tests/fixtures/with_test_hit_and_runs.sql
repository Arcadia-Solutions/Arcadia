-- the seed time requirement is 72 hours, a hit and run is notified after 24 hours and confirmed 72
-- hours later. one confirmed hit and run is enough to be warned
UPDATE arcadia_settings
SET seed_time_requirement_hours = 72,
    hit_and_run_notification_after_hours = 24,
    hit_and_run_confirmation_after_hours = 72,
    hit_and_run_warning_threshold = 1,
    hit_and_run_warning_duration_days = 7,
    hit_and_run_warning_message = 'Please seed your torrents';

INSERT INTO torrent_activities (torrent_id, user_id, completed_at, last_seen_seeding_at, total_seed_time)
VALUES
    -- stopped seeding too early
    (1, 100, NOW() - INTERVAL '6 days', NOW() - INTERVAL '2 days', 36000),
    -- never came back since the notification
    (2, 100, NOW() - INTERVAL '6 days', NOW() - INTERVAL '5 days', 36000),
    -- seeded again since the notification
    (1, 101, NOW() - INTERVAL '6 days', NOW() - INTERVAL '1 hour', 36000),
    -- reached the seed time requirement, then stopped
    (2, 101, NOW() - INTERVAL '30 days', NOW() - INTERVAL '20 days', 300000),
    -- reached the seed time requirement after the confirmation, which does not clear it
    (1, 102, NOW() - INTERVAL '30 days', NOW() - INTERVAL '1 hour', 300000),
    -- stopped recently
    (2, 102, NOW() - INTERVAL '6 days', NOW() - INTERVAL '1 hour', 36000),
    -- the uploader stopped seeding too early
    (1, 1, NULL, NOW() - INTERVAL '2 days', 36000),
    -- still seeding
    (2, 1, NULL, NOW() - INTERVAL '2 days', 36000);

INSERT INTO peers (peer_id, ip, port, agent, uploaded, downloaded, "left", seeder, torrent_id, user_id, active)
VALUES (E'\\xb001000000000000000000000000000000000001', '10.0.0.1', 6881, 'test', 0, 0, 0, true, 2, 1, true);

INSERT INTO hit_and_runs (user_id, torrent_id, created_at, confirmed_at, read_status)
VALUES
    (100, 2, NOW() - INTERVAL '4 days', NULL, TRUE),
    (101, 1, NOW() - INTERVAL '2 days', NULL, FALSE),
    (102, 1, NOW() - INTERVAL '9 days', NOW() - INTERVAL '6 days', FALSE);
