-- for the top titles, which count the snatches of a period. torrent_id is included so that the table is
-- only read for its pages modified since the last vacuum
CREATE INDEX torrent_activities_completed_at_index ON torrent_activities (completed_at) INCLUDE (torrent_id) WHERE completed_at IS NOT NULL;
