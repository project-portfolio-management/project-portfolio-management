-- OF-4b: decision deadlines (`decide_by`), named deciding role/forum (`deciding_forum`),
-- and `returned` outcome reason/count on proposals and gate reviews.

ALTER TABLE proposals ADD COLUMN IF NOT EXISTS decide_by date NULL;
ALTER TABLE proposals ADD COLUMN IF NOT EXISTS deciding_forum text NULL;
ALTER TABLE proposals ADD COLUMN IF NOT EXISTS return_reason text NULL;
ALTER TABLE proposals ADD COLUMN IF NOT EXISTS return_count integer NOT NULL DEFAULT 0;

ALTER TABLE proposals DROP CONSTRAINT IF EXISTS proposals_return_count_nonneg;
ALTER TABLE proposals
    ADD CONSTRAINT proposals_return_count_nonneg CHECK (return_count >= 0);

ALTER TABLE proposals DROP CONSTRAINT IF EXISTS proposals_deciding_forum_nonblank;
ALTER TABLE proposals
    ADD CONSTRAINT proposals_deciding_forum_nonblank
        CHECK (deciding_forum IS NULL OR btrim(deciding_forum, E' \t\r\n') <> '');

ALTER TABLE proposals DROP CONSTRAINT IF EXISTS proposals_return_reason_nonblank;
ALTER TABLE proposals
    ADD CONSTRAINT proposals_return_reason_nonblank
        CHECK (return_reason IS NULL OR btrim(return_reason, E' \t\r\n') <> '');

ALTER TABLE proposals DROP CONSTRAINT IF EXISTS proposals_returned_has_reason;
ALTER TABLE proposals
    ADD CONSTRAINT proposals_returned_has_reason
        CHECK (
            status <> 'returned'
            OR (return_reason IS NOT NULL AND btrim(return_reason, E' \t\r\n') <> '' AND return_count >= 1)
        );

ALTER TABLE gate_reviews ADD COLUMN IF NOT EXISTS decide_by date NULL;
ALTER TABLE gate_reviews ADD COLUMN IF NOT EXISTS deciding_forum text NULL;
ALTER TABLE gate_reviews ADD COLUMN IF NOT EXISTS return_reason text NULL;

ALTER TABLE gate_reviews DROP CONSTRAINT IF EXISTS gate_reviews_deciding_forum_nonblank;
ALTER TABLE gate_reviews
    ADD CONSTRAINT gate_reviews_deciding_forum_nonblank
        CHECK (deciding_forum IS NULL OR btrim(deciding_forum, E' \t\r\n') <> '');

ALTER TABLE gate_reviews DROP CONSTRAINT IF EXISTS gate_reviews_return_reason_nonblank;
ALTER TABLE gate_reviews
    ADD CONSTRAINT gate_reviews_return_reason_nonblank
        CHECK (return_reason IS NULL OR btrim(return_reason, E' \t\r\n') <> '');

ALTER TABLE gate_reviews DROP CONSTRAINT IF EXISTS gate_reviews_returned_has_reason;
ALTER TABLE gate_reviews
    ADD CONSTRAINT gate_reviews_returned_has_reason
        CHECK (
            decision <> 'returned'
            OR (return_reason IS NOT NULL AND btrim(return_reason, E' \t\r\n') <> '')
        );

CREATE INDEX IF NOT EXISTS proposals_decide_by
    ON proposals (decide_by)
    WHERE deleted_at IS NULL AND decide_by IS NOT NULL;

CREATE INDEX IF NOT EXISTS gate_reviews_decide_by
    ON gate_reviews (decide_by)
    WHERE decide_by IS NOT NULL;
