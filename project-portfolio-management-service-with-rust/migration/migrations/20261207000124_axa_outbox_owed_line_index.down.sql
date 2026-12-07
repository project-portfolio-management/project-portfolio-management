-- 20261207000124_axa_outbox_owed_line_index: restore the three-column index of migrations 109 and 114.
DROP INDEX IF EXISTS axa_outbox_owed_line;
CREATE INDEX axa_outbox_owed_line
    ON axa_outbox_owed (topic, key, id) WHERE state <> 'failed';
