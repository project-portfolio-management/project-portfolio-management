-- Roll back OF-4b decision deadlines and return tracking.

DROP INDEX IF EXISTS gate_reviews_decide_by;
DROP INDEX IF EXISTS proposals_decide_by;

ALTER TABLE gate_reviews DROP CONSTRAINT IF EXISTS gate_reviews_returned_has_reason;
ALTER TABLE gate_reviews DROP CONSTRAINT IF EXISTS gate_reviews_return_reason_nonblank;
ALTER TABLE gate_reviews DROP CONSTRAINT IF EXISTS gate_reviews_deciding_forum_nonblank;
ALTER TABLE gate_reviews DROP COLUMN IF EXISTS return_reason;
ALTER TABLE gate_reviews DROP COLUMN IF EXISTS deciding_forum;
ALTER TABLE gate_reviews DROP COLUMN IF EXISTS decide_by;

ALTER TABLE proposals DROP CONSTRAINT IF EXISTS proposals_returned_has_reason;
ALTER TABLE proposals DROP CONSTRAINT IF EXISTS proposals_return_reason_nonblank;
ALTER TABLE proposals DROP CONSTRAINT IF EXISTS proposals_deciding_forum_nonblank;
ALTER TABLE proposals DROP CONSTRAINT IF EXISTS proposals_return_count_nonneg;
ALTER TABLE proposals DROP COLUMN IF EXISTS return_count;
ALTER TABLE proposals DROP COLUMN IF EXISTS return_reason;
ALTER TABLE proposals DROP COLUMN IF EXISTS deciding_forum;
ALTER TABLE proposals DROP COLUMN IF EXISTS decide_by;
