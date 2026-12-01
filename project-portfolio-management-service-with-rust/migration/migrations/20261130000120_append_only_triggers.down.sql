-- Roll back 20261130000120_append_only_triggers.

DROP TRIGGER IF EXISTS cutover_cosign_insert_guard ON cutover_cosignatures;
DROP FUNCTION IF EXISTS cutover_cosign_insert_guard();

DROP TRIGGER IF EXISTS task_transitions_append_only_guard ON task_transitions;
DROP TRIGGER IF EXISTS key_result_check_ins_append_only_guard ON key_result_check_ins;
DROP TRIGGER IF EXISTS phase_transitions_append_only_guard ON phase_transitions;
DROP TRIGGER IF EXISTS comment_edits_append_only_guard ON comment_edits;
DROP TRIGGER IF EXISTS milestone_slips_append_only_guard ON milestone_slips;
DROP TRIGGER IF EXISTS cost_rates_append_only_guard ON cost_rates;
DROP TRIGGER IF EXISTS access_records_append_only_guard ON access_records;
DROP TRIGGER IF EXISTS access_confirmations_append_only_guard ON access_confirmations;
DROP FUNCTION IF EXISTS ppm_append_only_guard();
