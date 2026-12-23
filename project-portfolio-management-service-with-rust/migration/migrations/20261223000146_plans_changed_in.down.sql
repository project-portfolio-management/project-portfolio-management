DROP TRIGGER IF EXISTS plans_changed_in ON plans;
DROP FUNCTION IF EXISTS plans_changed_in();
DROP INDEX IF EXISTS plans_changed_in;
ALTER TABLE plans DROP COLUMN IF EXISTS changed_in;
