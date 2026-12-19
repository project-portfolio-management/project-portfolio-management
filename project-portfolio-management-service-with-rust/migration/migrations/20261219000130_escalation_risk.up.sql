-- 20261219000130_escalation_risk (OF-3b): the risk an escalation is about, and the risk as it stood at each level.
-- An escalation raised before this names no risk, and nothing is guessed for it.

ALTER TABLE escalations ADD COLUMN IF NOT EXISTS risk_pid UUID;
-- Title, description, mitigation, status, probability and impact, copied when the escalation is raised and each time it goes
-- up a level. Null when the escalation names no risk, for the other events, and when the risk was deleted by then.
ALTER TABLE escalation_events ADD COLUMN IF NOT EXISTS risk JSONB;
