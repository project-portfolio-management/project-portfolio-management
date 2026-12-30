-- 20261230000148_axa_outbox_guards, rolled back: the index and guard functions of `axa-transactional-outbox` 0.5.5.

DROP INDEX IF EXISTS axa_outbox_owed_line;

DO $$
DECLARE
    cols smallint;
BEGIN
    SELECT i.indnatts INTO cols
    FROM pg_class idx
    JOIN pg_namespace n ON n.oid = idx.relnamespace
    JOIN pg_index i ON i.indexrelid = idx.oid
    WHERE n.nspname = current_schema()
      AND idx.relname = 'axa_outbox_owed_line'
      AND idx.relkind = 'i';
    IF cols = 3 THEN
        DROP INDEX axa_outbox_owed_line;
    END IF;
    CREATE INDEX IF NOT EXISTS axa_outbox_owed_line
        ON axa_outbox_owed (topic, key, tenant, id) WHERE state <> 'failed';
END
$$;

CREATE OR REPLACE FUNCTION axa_outbox_owed_guard() RETURNS trigger
LANGUAGE plpgsql AS $$
BEGIN
    IF TG_OP = 'TRUNCATE' THEN
        RAISE EXCEPTION 'TRUNCATE on axa_outbox_owed is refused: it is derived from the record';
    END IF;
    IF pg_trigger_depth() > 1 THEN
        RETURN coalesce(NEW, OLD);
    END IF;
    IF TG_OP = 'UPDATE'
        AND to_jsonb(NEW) - 'held_since' - 'recheck_at' - 'sending_since'
            = to_jsonb(OLD) - 'held_since' - 'recheck_at' - 'sending_since'
        AND (NEW.sending_since IS NOT DISTINCT FROM OLD.sending_since
            OR (OLD.sending_since IS NULL AND OLD.state = 'claimed'
                AND NEW.sending_since <= now()))
        AND (NEW.held_since IS NULL OR NEW.held_since <= now())
        AND (NEW.recheck_at IS NULL OR NEW.recheck_at <= now() + interval '1 day')
    THEN
        RETURN NEW;
    END IF;
    RAISE EXCEPTION '% on axa_outbox_owed is refused: it changes only as the record does',
        TG_OP;
END
$$;

CREATE OR REPLACE FUNCTION axa_outbox_leases_guard() RETURNS trigger
LANGUAGE plpgsql AS $$
BEGIN
    IF NEW.heard_at > now() THEN
        RAISE EXCEPTION 'a lease in axa_outbox_leases cannot be heard from in the future';
    END IF;
    IF TG_OP = 'UPDATE' AND (NEW.claim <> OLD.claim OR NEW.relay <> OLD.relay) THEN
        RAISE EXCEPTION 'a lease in axa_outbox_leases cannot change its claim or relay';
    END IF;
    RETURN NEW;
END
$$;
