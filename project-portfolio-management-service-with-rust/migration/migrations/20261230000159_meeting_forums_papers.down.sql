DROP TRIGGER IF EXISTS meeting_papers_guard ON meeting_papers;
DROP FUNCTION IF EXISTS meeting_papers_guard();
DROP TABLE IF EXISTS meeting_papers;
DROP INDEX IF EXISTS meetings_plan_forum_idx;
ALTER TABLE meetings DROP CONSTRAINT IF EXISTS meetings_forum_valid;
ALTER TABLE meetings DROP COLUMN IF EXISTS forum;
