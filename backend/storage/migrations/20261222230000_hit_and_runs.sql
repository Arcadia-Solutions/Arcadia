ALTER TYPE user_permissions_enum ADD VALUE 'view_foreign_hit_and_runs';

ALTER TABLE arcadia_settings
    -- hit and runs are disabled when NULL
    ADD COLUMN seed_time_requirement_hours INT DEFAULT NULL,
    -- how long a user can stop seeding before being notified of a pending hit and run
    ADD COLUMN hit_and_run_notification_after_hours INT NOT NULL DEFAULT 24,
    -- how long after that notification the hit and run is confirmed
    ADD COLUMN hit_and_run_confirmation_after_hours INT NOT NULL DEFAULT 72,
    -- users are never warned for their hit and runs when NULL
    ADD COLUMN hit_and_run_warning_threshold INT DEFAULT NULL,
    ADD COLUMN hit_and_run_warning_duration_days INT NOT NULL DEFAULT 14,
    ADD COLUMN hit_and_run_warning_message TEXT DEFAULT NULL;

CREATE TABLE hit_and_runs (
    user_id INT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    torrent_id INT NOT NULL REFERENCES torrents(id) ON DELETE CASCADE,
    -- when the user was notified, the hit and run is pending until it is confirmed
    created_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT NOW(),
    -- a confirmed hit and run is permanent, seeding the torrent again only cancels a pending one
    confirmed_at TIMESTAMP WITH TIME ZONE,
    -- when the user was warned for reaching the threshold with this hit and run, each one only
    -- counts towards a single warning
    warned_at TIMESTAMP WITH TIME ZONE,
    read_status BOOLEAN NOT NULL DEFAULT FALSE,
    PRIMARY KEY (user_id, torrent_id)
);
CREATE INDEX hit_and_runs_torrent_id_index ON hit_and_runs (torrent_id);
