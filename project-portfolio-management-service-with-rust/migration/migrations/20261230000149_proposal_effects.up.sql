-- OF-14: expected effect on quality, safety, and equality beside money on proposals.
ALTER TABLE proposals
    ADD COLUMN IF NOT EXISTS quality_effect TEXT NOT NULL DEFAULT 'not_assessed',
    ADD COLUMN IF NOT EXISTS safety_effect TEXT NOT NULL DEFAULT 'not_assessed',
    ADD COLUMN IF NOT EXISTS equality_effect TEXT NOT NULL DEFAULT 'not_assessed';

ALTER TABLE proposals
    DROP CONSTRAINT IF EXISTS proposals_quality_effect_non_blank,
    ADD CONSTRAINT proposals_quality_effect_non_blank CHECK (length(btrim(quality_effect, E' \t\r\n')) > 0),
    DROP CONSTRAINT IF EXISTS proposals_safety_effect_non_blank,
    ADD CONSTRAINT proposals_safety_effect_non_blank CHECK (length(btrim(safety_effect, E' \t\r\n')) > 0),
    DROP CONSTRAINT IF EXISTS proposals_equality_effect_non_blank,
    ADD CONSTRAINT proposals_equality_effect_non_blank CHECK (length(btrim(equality_effect, E' \t\r\n')) > 0);
