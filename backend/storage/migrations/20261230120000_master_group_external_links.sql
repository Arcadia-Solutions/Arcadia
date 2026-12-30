ALTER TABLE master_groups ADD COLUMN external_links TEXT [] NOT NULL DEFAULT '{}';
-- finds the master groups listing a link, only with `external_links @> ARRAY[link]`
CREATE INDEX master_groups_external_links_index ON master_groups USING GIN (external_links);
CREATE INDEX title_groups_master_group_id_index ON title_groups (master_group_id);
