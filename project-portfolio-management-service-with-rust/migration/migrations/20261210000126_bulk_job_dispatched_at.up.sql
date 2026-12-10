-- 20261210000126_bulk_job_dispatched_at (AU-93): when the job was last handed to the worker queue. A queued job without
-- it (the hand-off failed after the job row committed) is handed over again by a keyed import replay or the sweep.
-- Jobs past `queued` were dispatched; a queued one is left without, so the sweep hands it over again (a claim has
-- one winner, so a second hand-off is safe).
ALTER TABLE bulk_jobs ADD COLUMN dispatched_at timestamptz;
UPDATE bulk_jobs SET dispatched_at = created_at WHERE status <> 'queued';
