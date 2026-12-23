-- 20261223000135_audit_logs_indexes (AU-135): the audit trail had no index but its key, so each read by record or by action
-- walked every row. Chosen with EXPLAIN on 1.5 million rows (spec §10, `audit_logs`): one record's history, newest first,
-- and the rows of an action, all of them or in a window of time.
--
-- Each build takes a SHARE lock: reads go on, and every write that is audited waits until the migration ends. How to build
-- them before the upgrade without that wait is in operations/upgrade-and-migration.md; the names are then found here and
-- nothing is built.

CREATE INDEX IF NOT EXISTS audit_logs_by_entity ON audit_logs (entity_pid, id DESC);
CREATE INDEX IF NOT EXISTS audit_logs_by_action ON audit_logs (action, created_at);
