-- 20261130000120_append_only_triggers: enforce append-only invariants at the database layer (review checklist Database #3)
-- on the eight strictly append-only tables that previously lacked triggers, and refuse cutover co-signature inserts
-- when the decision is not open. Allows `ppm.audit_pseudonymise = 'on'` UPDATEs for GDPR data-subject pseudonymisation.

CREATE OR REPLACE FUNCTION ppm_append_only_guard() RETURNS trigger LANGUAGE plpgsql AS $$
BEGIN
  IF current_setting('ppm.audit_pseudonymise', true) = 'on' AND TG_OP = 'UPDATE' THEN
    RETURN NEW;
  END IF;
  RAISE EXCEPTION '% is append-only', TG_TABLE_NAME;
END $$;

DROP TRIGGER IF EXISTS access_confirmations_append_only_guard ON access_confirmations;
CREATE TRIGGER access_confirmations_append_only_guard
  BEFORE UPDATE OR DELETE ON access_confirmations
  FOR EACH ROW EXECUTE FUNCTION ppm_append_only_guard();

DROP TRIGGER IF EXISTS access_records_append_only_guard ON access_records;
CREATE TRIGGER access_records_append_only_guard
  BEFORE UPDATE OR DELETE ON access_records
  FOR EACH ROW EXECUTE FUNCTION ppm_append_only_guard();

DROP TRIGGER IF EXISTS cost_rates_append_only_guard ON cost_rates;
CREATE TRIGGER cost_rates_append_only_guard
  BEFORE UPDATE OR DELETE ON cost_rates
  FOR EACH ROW EXECUTE FUNCTION ppm_append_only_guard();

DROP TRIGGER IF EXISTS milestone_slips_append_only_guard ON milestone_slips;
CREATE TRIGGER milestone_slips_append_only_guard
  BEFORE UPDATE OR DELETE ON milestone_slips
  FOR EACH ROW EXECUTE FUNCTION ppm_append_only_guard();

DROP TRIGGER IF EXISTS comment_edits_append_only_guard ON comment_edits;
CREATE TRIGGER comment_edits_append_only_guard
  BEFORE UPDATE OR DELETE ON comment_edits
  FOR EACH ROW EXECUTE FUNCTION ppm_append_only_guard();

DROP TRIGGER IF EXISTS phase_transitions_append_only_guard ON phase_transitions;
CREATE TRIGGER phase_transitions_append_only_guard
  BEFORE UPDATE OR DELETE ON phase_transitions
  FOR EACH ROW EXECUTE FUNCTION ppm_append_only_guard();

DROP TRIGGER IF EXISTS key_result_check_ins_append_only_guard ON key_result_check_ins;
CREATE TRIGGER key_result_check_ins_append_only_guard
  BEFORE UPDATE OR DELETE ON key_result_check_ins
  FOR EACH ROW EXECUTE FUNCTION ppm_append_only_guard();

DROP TRIGGER IF EXISTS task_transitions_append_only_guard ON task_transitions;
CREATE TRIGGER task_transitions_append_only_guard
  BEFORE UPDATE OR DELETE ON task_transitions
  FOR EACH ROW EXECUTE FUNCTION ppm_append_only_guard();

CREATE OR REPLACE FUNCTION cutover_cosign_insert_guard() RETURNS trigger LANGUAGE plpgsql AS $$
DECLARE st text;
BEGIN
  SELECT status INTO st FROM cutover_decisions WHERE pid = NEW.decision_pid;
  IF st IS DISTINCT FROM 'open' THEN
    RAISE EXCEPTION 'co-signatures are recorded only while the cutover decision is open';
  END IF;
  RETURN NEW;
END $$;

DROP TRIGGER IF EXISTS cutover_cosign_insert_guard ON cutover_cosignatures;
CREATE TRIGGER cutover_cosign_insert_guard
  BEFORE INSERT ON cutover_cosignatures
  FOR EACH ROW EXECUTE FUNCTION cutover_cosign_insert_guard();
