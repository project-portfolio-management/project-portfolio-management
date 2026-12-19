-- 20261219000133_axa_outbox_functions: the two trigger functions of `axa-transactional-outbox` 0.5.2 (axa 0.26), as its
-- `SETUP_STATEMENTS` make them. They name the outbox by the schema of the table that fired, where 0.5.0 looked in
-- `public`, and their `search_path` holds `pg_catalog` alone. Nothing else in that crate's statements changed but the
-- rebuild of an old index, which 20261207000124 did. No table is rewritten. The down step restores the 0.5.0 functions.
-- They run with their owner's rights, so only the owner may attach them to a table; the triggers that exist are not affected.

CREATE OR REPLACE FUNCTION axa_outbox_owe() RETURNS trigger
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog AS $$
BEGIN
    IF TG_TABLE_SCHEMA LIKE 'pg_temp%' OR TG_TABLE_NAME <> 'axa_outbox_events' THEN
        RAISE EXCEPTION 'axa_outbox_owe only runs on axa_outbox_events';
    END IF;
    EXECUTE pg_catalog.format(
        'INSERT INTO %I.axa_outbox_owed (event_id, id, topic, key, tenant) VALUES ($1, $2, $3, $4, $5)',
        TG_TABLE_SCHEMA
    ) USING NEW.event_id, NEW.id, NEW.topic, NEW.key, NEW.tenant;
    RETURN NULL;
END
$$;

CREATE OR REPLACE FUNCTION axa_outbox_follow() RETURNS trigger
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog AS $$
DECLARE
    owed CONSTANT text := pg_catalog.format('%I.axa_outbox_owed', TG_TABLE_SCHEMA);
BEGIN
    IF TG_TABLE_SCHEMA LIKE 'pg_temp%' OR TG_TABLE_NAME <> 'axa_outbox_attempts' THEN
        RAISE EXCEPTION 'axa_outbox_follow only runs on axa_outbox_attempts';
    END IF;
    IF NEW.outcome = 'claimed' THEN
        EXECUTE 'UPDATE ' || owed || '
            SET state = ''claimed'', claim = $1, reason = NULL, sending_since = NULL,
                held_since = NULL, recheck_at = NULL
            WHERE event_id = $2'
            USING NEW.claim, NEW.event_id;
    ELSIF NEW.outcome IN ('returned', 'imported') THEN
        EXECUTE 'UPDATE ' || owed || '
            SET state = ''pending'', claim = NULL, sending_since = NULL, reason = $1,
                retry_at = coalesce($2, $3)
            WHERE event_id = $4'
            USING NEW.reason, NEW.retry_at, NEW.at, NEW.event_id;
    ELSIF NEW.outcome IN ('rejected', 'lost') THEN
        EXECUTE 'UPDATE ' || owed || '
            SET state = ''pending'', claim = NULL, sending_since = NULL, reason = $1, charges = charges + 1,
                retry_at = coalesce($2, $3)
            WHERE event_id = $4'
            USING NEW.reason, NEW.retry_at, NEW.at, NEW.event_id;
    ELSIF NEW.outcome IN ('failed', 'abandoned') THEN
        EXECUTE 'UPDATE ' || owed || '
            SET state = ''failed'', claim = NULL, sending_since = NULL, reason = $1, charges = charges + 1,
                held_since = NULL, recheck_at = NULL
            WHERE event_id = $2'
            USING NEW.reason, NEW.event_id;
    ELSIF NEW.outcome = 'released' THEN
        EXECUTE 'UPDATE ' || owed || '
            SET state = ''pending'', claim = NULL, sending_since = NULL, reason = NULL, charges = 0, retry_at = $1
            WHERE event_id = $2'
            USING NEW.at, NEW.event_id;
    ELSE
        -- delivered, refused, and erased: nothing more is owed.
        EXECUTE 'DELETE FROM ' || owed || ' WHERE event_id = $1'
            USING NEW.event_id;
    END IF;
    RETURN NULL;
END
$$;

REVOKE ALL ON FUNCTION axa_outbox_owe(), axa_outbox_follow() FROM PUBLIC;
