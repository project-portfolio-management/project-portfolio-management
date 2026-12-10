-- 20261210000125_bulk_job_claim_token (AU-90): the worker that claims a bulk job writes a fresh token here; its heartbeats
-- and terminal writes need that token, so a worker whose lease the sweep reclaimed can no longer write the job.
ALTER TABLE bulk_jobs ADD COLUMN claim_token uuid;
