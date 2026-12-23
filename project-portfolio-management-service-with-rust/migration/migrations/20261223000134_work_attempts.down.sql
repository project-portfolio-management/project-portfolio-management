-- Undoes 20261223000134_work_attempts.up.sql. The origin it gave to drafts stays: it is what they are.
ALTER TABLE director_packs DROP CONSTRAINT IF EXISTS director_packs_reviewed_first;
ALTER TABLE scheduled_job_runs DROP COLUMN IF EXISTS first_started_at;
DROP TABLE IF EXISTS work_attempts;
