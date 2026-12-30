-- a master group can be named after a title group, whose name has no length limit
ALTER TABLE master_groups ALTER COLUMN name TYPE TEXT;
