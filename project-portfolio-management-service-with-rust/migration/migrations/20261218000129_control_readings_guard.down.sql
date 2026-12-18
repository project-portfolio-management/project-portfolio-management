-- 20261218000129_control_readings_guard: undo the up file beside it.

DROP TRIGGER IF EXISTS control_readings_guard ON control_readings;
DROP FUNCTION IF EXISTS control_readings_guard();
