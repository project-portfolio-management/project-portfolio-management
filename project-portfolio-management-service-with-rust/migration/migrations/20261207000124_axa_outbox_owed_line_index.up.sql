-- 20261207000124_axa_outbox_owed_line_index: migration 20261206000123 used CREATE INDEX IF NOT EXISTS on
-- axa_outbox_owed_line, which PostgreSQL skipped because migrations 109 and 114 had already created an index of
-- that name on (topic, key, id) without tenant. Recreate it with axa-transactional-outbox 0.5's four columns.
DROP INDEX IF EXISTS axa_outbox_owed_line;
CREATE INDEX axa_outbox_owed_line
    ON axa_outbox_owed (topic, key, tenant, id) WHERE state <> 'failed';
