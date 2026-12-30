ALTER TABLE proposals
    DROP CONSTRAINT IF EXISTS proposals_quality_effect_non_blank,
    DROP CONSTRAINT IF EXISTS proposals_safety_effect_non_blank,
    DROP CONSTRAINT IF EXISTS proposals_equality_effect_non_blank,
    DROP COLUMN IF EXISTS quality_effect,
    DROP COLUMN IF EXISTS safety_effect,
    DROP COLUMN IF EXISTS equality_effect;
