-- OF-6: one accountable owner, owner role, owner status (`confirmed`/`interim`/`vacant`),
-- and authority declaration (`yes`/`in_part`/`no`/`not_asked` + `authority_missing`) on milestones.

ALTER TABLE milestones ADD COLUMN IF NOT EXISTS owner_ref text NULL;
ALTER TABLE milestones ADD COLUMN IF NOT EXISTS owner_role text NULL;
ALTER TABLE milestones ADD COLUMN IF NOT EXISTS owner_status text NOT NULL DEFAULT 'confirmed';
ALTER TABLE milestones ADD COLUMN IF NOT EXISTS authority_held text NOT NULL DEFAULT 'not_asked';
ALTER TABLE milestones ADD COLUMN IF NOT EXISTS authority_missing text NULL;

ALTER TABLE milestones DROP CONSTRAINT IF EXISTS milestones_owner_status_valid;
ALTER TABLE milestones
    ADD CONSTRAINT milestones_owner_status_valid
        CHECK (owner_status IN ('confirmed', 'interim', 'vacant'));

ALTER TABLE milestones DROP CONSTRAINT IF EXISTS milestones_authority_held_valid;
ALTER TABLE milestones
    ADD CONSTRAINT milestones_authority_held_valid
        CHECK (authority_held IN ('yes', 'in_part', 'no', 'not_asked'));

ALTER TABLE milestones DROP CONSTRAINT IF EXISTS milestones_owner_role_nonblank;
ALTER TABLE milestones
    ADD CONSTRAINT milestones_owner_role_nonblank
        CHECK (owner_role IS NULL OR btrim(owner_role, E' \t\r\n') <> '');

ALTER TABLE milestones DROP CONSTRAINT IF EXISTS milestones_authority_missing_nonblank;
ALTER TABLE milestones
    ADD CONSTRAINT milestones_authority_missing_nonblank
        CHECK (authority_missing IS NULL OR btrim(authority_missing, E' \t\r\n') <> '');

ALTER TABLE milestones DROP CONSTRAINT IF EXISTS milestones_authority_no_has_missing;
ALTER TABLE milestones
    ADD CONSTRAINT milestones_authority_no_has_missing
        CHECK (
            authority_held <> 'no'
            OR (authority_missing IS NOT NULL AND btrim(authority_missing, E' \t\r\n') <> '')
        );

ALTER TABLE milestones DROP CONSTRAINT IF EXISTS milestones_authority_missing_allowed;
ALTER TABLE milestones
    ADD CONSTRAINT milestones_authority_missing_allowed
        CHECK (authority_missing IS NULL OR authority_held IN ('in_part', 'no'));

CREATE INDEX IF NOT EXISTS milestones_authority_no
    ON milestones (plan_pid)
    WHERE deleted_at IS NULL AND done = FALSE AND authority_held = 'no';
