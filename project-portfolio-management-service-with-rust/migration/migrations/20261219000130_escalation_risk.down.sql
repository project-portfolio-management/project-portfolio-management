-- 20261219000130_escalation_risk: undo the up file beside it.

ALTER TABLE escalation_events DROP COLUMN IF EXISTS risk;
ALTER TABLE escalations DROP COLUMN IF EXISTS risk_pid;
