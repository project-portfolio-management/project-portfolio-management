-- 20261219000131_erasure_reaches_history: undo the up file beside it.

CREATE OR REPLACE FUNCTION escalation_events_append_only() RETURNS trigger LANGUAGE plpgsql AS $$
BEGIN RAISE EXCEPTION 'escalation_events is append-only'; END $$;

CREATE OR REPLACE FUNCTION framework_versions_append_only() RETURNS trigger LANGUAGE plpgsql AS $$
BEGIN RAISE EXCEPTION 'framework_versions is append-only'; END $$;

CREATE OR REPLACE FUNCTION processes_refuse_change() RETURNS trigger LANGUAGE plpgsql AS $$
BEGIN RAISE EXCEPTION '% is append-only', TG_TABLE_NAME; END $$;
