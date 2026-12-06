-- AU-5: the rollups read a plan tree one level at a time, by parent.
CREATE INDEX IF NOT EXISTS plans_parent_pid ON plans (parent_pid) WHERE deleted_at IS NULL;
