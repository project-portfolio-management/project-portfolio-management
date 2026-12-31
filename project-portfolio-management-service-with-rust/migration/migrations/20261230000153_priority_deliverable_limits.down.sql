-- Roll back OF-5 priority and deliverable limits.

DROP TRIGGER IF EXISTS limit_overrides_no_change ON limit_overrides;
DROP FUNCTION IF EXISTS limit_overrides_append_only();
DROP INDEX IF EXISTS limit_overrides_kind_decided;
DROP INDEX IF EXISTS limit_overrides_plan;
DROP TABLE IF EXISTS limit_overrides;
DROP TABLE IF EXISTS work_limits;

DROP INDEX IF EXISTS objectives_rank_per_period;
ALTER TABLE objectives DROP CONSTRAINT IF EXISTS objectives_replaces_nonblank;
ALTER TABLE objectives DROP CONSTRAINT IF EXISTS objectives_rank_positive;
ALTER TABLE objectives DROP COLUMN IF EXISTS replaces;
ALTER TABLE objectives DROP COLUMN IF EXISTS rank;
