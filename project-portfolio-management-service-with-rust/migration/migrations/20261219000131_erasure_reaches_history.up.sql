-- 20261219000131_erasure_reaches_history (AU-117): a person can be erased from four append-only records that refused every
-- update, so that erasing anyone named there changed nothing at all. Under `ppm.audit_pseudonymise`, which only the
-- erasure sets, and only for its own transaction, the reference to the person may change and nothing else of the row.

CREATE OR REPLACE FUNCTION escalation_events_append_only() RETURNS trigger LANGUAGE plpgsql AS $$
BEGIN
  IF TG_OP = 'UPDATE' AND current_setting('ppm.audit_pseudonymise', true) = 'on'
     AND to_jsonb(NEW) - 'actor' = to_jsonb(OLD) - 'actor' THEN
    RETURN NEW;
  END IF;
  RAISE EXCEPTION 'escalation_events is append-only';
END $$;

CREATE OR REPLACE FUNCTION framework_versions_append_only() RETURNS trigger LANGUAGE plpgsql AS $$
BEGIN
  IF TG_OP = 'UPDATE' AND current_setting('ppm.audit_pseudonymise', true) = 'on'
     AND to_jsonb(NEW) - 'created_by' = to_jsonb(OLD) - 'created_by' THEN
    RETURN NEW;
  END IF;
  RAISE EXCEPTION 'framework_versions is append-only';
END $$;

-- On `process_versions` (`created_by`, and the `person_ref` of each step) and `process_execution_logs` (`actor`).
CREATE OR REPLACE FUNCTION processes_refuse_change() RETURNS trigger LANGUAGE plpgsql AS $$
DECLARE
  was jsonb;
  now_is jsonb;
BEGIN
  IF TG_OP = 'UPDATE' AND current_setting('ppm.audit_pseudonymise', true) = 'on' THEN
    was := to_jsonb(OLD) - 'actor' - 'created_by';
    now_is := to_jsonb(NEW) - 'actor' - 'created_by';
    IF TG_TABLE_NAME = 'process_versions' THEN
      was := jsonb_set(was, '{steps}', (SELECT COALESCE(jsonb_agg(s - 'person_ref' ORDER BY n), '[]')
        FROM jsonb_array_elements(was->'steps') WITH ORDINALITY AS t(s, n)));
      now_is := jsonb_set(now_is, '{steps}', (SELECT COALESCE(jsonb_agg(s - 'person_ref' ORDER BY n), '[]')
        FROM jsonb_array_elements(now_is->'steps') WITH ORDINALITY AS t(s, n)));
    END IF;
    IF now_is = was THEN
      RETURN NEW;
    END IF;
  END IF;
  RAISE EXCEPTION '% is append-only', TG_TABLE_NAME;
END $$;
