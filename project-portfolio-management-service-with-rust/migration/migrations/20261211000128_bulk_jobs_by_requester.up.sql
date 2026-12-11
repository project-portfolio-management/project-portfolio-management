-- 20261211000128_bulk_jobs_by_requester (AU-99): the list of a caller's own jobs, newest first, reads
-- (entity, requested_by) in id order, so it does not walk every job to find one person's.

CREATE INDEX IF NOT EXISTS bulk_jobs_by_requester ON bulk_jobs (entity, requested_by, id DESC);
