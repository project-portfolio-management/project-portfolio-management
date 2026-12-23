-- 20261223000146_plans_changed_in (AU-190): each plan has the number of the transaction that last wrote it, so that each
-- replica of the service can find the plans that changed since it last looked, and write them to its own search index.
--
-- The time of a change would not do: a transaction can commit after a later one, and `updated_at` is the time of creation.
-- A plan from before this migration has no number until it changes; the index is filled once from all plans.

ALTER TABLE plans ADD COLUMN IF NOT EXISTS changed_in xid8;

CREATE OR REPLACE FUNCTION plans_changed_in() RETURNS trigger LANGUAGE plpgsql AS $$
BEGIN
  NEW.changed_in := pg_current_xact_id();
  RETURN NEW;
END $$;

CREATE OR REPLACE TRIGGER plans_changed_in BEFORE INSERT OR UPDATE ON plans FOR EACH ROW EXECUTE FUNCTION plans_changed_in();

CREATE INDEX IF NOT EXISTS plans_changed_in ON plans (changed_in, id);
