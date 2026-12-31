-- Roll back OF-6 milestone owner and authority columns.

DROP INDEX IF EXISTS milestones_authority_no;
ALTER TABLE milestones DROP CONSTRAINT IF EXISTS milestones_authority_missing_allowed;
ALTER TABLE milestones DROP CONSTRAINT IF EXISTS milestones_authority_no_has_missing;
ALTER TABLE milestones DROP CONSTRAINT IF EXISTS milestones_authority_missing_nonblank;
ALTER TABLE milestones DROP CONSTRAINT IF EXISTS milestones_owner_role_nonblank;
ALTER TABLE milestones DROP CONSTRAINT IF EXISTS milestones_authority_held_valid;
ALTER TABLE milestones DROP CONSTRAINT IF EXISTS milestones_owner_status_valid;
ALTER TABLE milestones DROP COLUMN IF EXISTS authority_missing;
ALTER TABLE milestones DROP COLUMN IF EXISTS authority_held;
ALTER TABLE milestones DROP COLUMN IF EXISTS owner_status;
ALTER TABLE milestones DROP COLUMN IF EXISTS owner_role;
ALTER TABLE milestones DROP COLUMN IF EXISTS owner_ref;
