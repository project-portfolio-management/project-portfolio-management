-- Roll back OF-3c risk mitigations table.
DROP INDEX IF EXISTS risk_mitigations_done_completed_at;
DROP INDEX IF EXISTS risk_mitigations_plan;
DROP INDEX IF EXISTS risk_mitigations_risk;
DROP TABLE IF EXISTS risk_mitigations;
