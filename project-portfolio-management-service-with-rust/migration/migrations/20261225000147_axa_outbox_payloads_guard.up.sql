-- 20261225000147_axa_outbox_payloads_guard: the trigger function that guards the payloads of the outbox, from
-- `axa-transactional-outbox` 0.5.3 (axa 0.28, OBX-30), as its `SETUP_STATEMENTS` make it. It names the attempts by the schema of the
-- table that fired, and its `search_path` holds `pg_catalog` alone, so a temporary table called `axa_outbox_attempts` cannot stand in for
-- the real one and let a payload be blanked. Nothing else in that crate's statements changed. No table is rewritten.
-- The down step restores the function of 0.5.2.

CREATE OR REPLACE FUNCTION axa_outbox_payloads_guard() RETURNS trigger
LANGUAGE plpgsql SET search_path = pg_catalog AS $$
DECLARE
    erased boolean := false;
BEGIN
    IF TG_OP = 'UPDATE'
        AND NEW.payload IS NULL AND NEW.sealed IS NULL
        AND (OLD.payload IS NOT NULL OR OLD.sealed IS NOT NULL)
        AND to_jsonb(NEW) - 'payload' - 'sealed' = to_jsonb(OLD) - 'payload' - 'sealed'
    THEN
        EXECUTE pg_catalog.format(
            'SELECT EXISTS (SELECT 1 FROM %I.axa_outbox_attempts
                WHERE event_id = $1 AND outcome = ''erased'')',
            TG_TABLE_SCHEMA
        ) INTO erased USING OLD.event_id;
    END IF;
    IF erased THEN
        RETURN NEW;
    END IF;
    RAISE EXCEPTION '% on axa_outbox_payloads is refused: a payload is only blanked, once erased',
        TG_OP;
END
$$;
