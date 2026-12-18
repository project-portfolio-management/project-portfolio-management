-- 20261218000129_control_readings_guard (AG-4): a control reading is a record. Only its acceptance is written later, once;
-- nothing else of it changes, and it is not deleted. (20260825000002_controls says that readings have no update path. They
-- have this one: accepting a failing reading sets `accepted_at` and `accepted_reason`.)

CREATE OR REPLACE FUNCTION control_readings_guard() RETURNS trigger LANGUAGE plpgsql AS $$
BEGIN
  IF TG_OP = 'DELETE' THEN
    RAISE EXCEPTION 'control_readings is append-only';
  END IF;
  IF to_jsonb(NEW) - 'accepted_at' - 'accepted_reason' IS DISTINCT FROM
     to_jsonb(OLD) - 'accepted_at' - 'accepted_reason' THEN
    RAISE EXCEPTION 'control_readings is append-only: only an acceptance is written later';
  END IF;
  IF OLD.accepted_at IS NOT NULL OR NEW.accepted_at IS NULL THEN
    RAISE EXCEPTION 'control_readings: a reading is accepted once';
  END IF;
  RETURN NEW;
END $$;

DROP TRIGGER IF EXISTS control_readings_guard ON control_readings;
CREATE TRIGGER control_readings_guard
  BEFORE UPDATE OR DELETE ON control_readings
  FOR EACH ROW EXECUTE FUNCTION control_readings_guard();
