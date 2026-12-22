-- for the tracker, which looks for a previous payment of the torrent when a user starts leeching it
CREATE INDEX bonus_points_logs_snatch_cost_deduction_index ON bonus_points_logs (user_id, item_id) WHERE action = 'snatch_cost_deduction';
