DROP TRIGGER IF EXISTS consultation_themes_no_edit_after_close ON consultation_themes;
DROP FUNCTION IF EXISTS consultation_themes_closed_immutable();
DROP TRIGGER IF EXISTS consultations_no_edit_after_close ON consultations;
DROP FUNCTION IF EXISTS consultations_closed_immutable();
DROP INDEX IF EXISTS consultation_themes_plan;
DROP INDEX IF EXISTS consultation_themes_consultation;
DROP TABLE IF EXISTS consultation_themes;
DROP INDEX IF EXISTS consultations_plan;
DROP TABLE IF EXISTS consultations;
