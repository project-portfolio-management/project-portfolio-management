DROP TRIGGER IF EXISTS stop_checklist_dependants_no_edit_after_complete ON stop_checklist_dependants;
DROP FUNCTION IF EXISTS stop_checklist_dependants_completed_immutable();
DROP TRIGGER IF EXISTS stop_checklists_no_edit_after_complete ON stop_checklists;
DROP FUNCTION IF EXISTS stop_checklists_completed_immutable();
DROP INDEX IF EXISTS stop_checklist_dependants_plan;
DROP INDEX IF EXISTS stop_checklist_dependants_checklist;
DROP TABLE IF EXISTS stop_checklist_dependants;
DROP TABLE IF EXISTS stop_checklists;
