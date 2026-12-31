-- OF-7b: benefit-to-objective link and plan-to-plan `enables` links recording parent version.

ALTER TABLE benefits ADD COLUMN IF NOT EXISTS objective_pid uuid NULL;

CREATE INDEX IF NOT EXISTS benefits_objective_pid
    ON benefits (objective_pid)
    WHERE deleted_at IS NULL AND objective_pid IS NOT NULL;

CREATE TABLE IF NOT EXISTS plan_enabling_links (
    id bigserial PRIMARY KEY,
    pid uuid NOT NULL UNIQUE,
    enabling_plan_pid uuid NOT NULL,
    parent_plan_pid uuid NOT NULL,
    parent_version text NOT NULL,
    note text NULL,
    created_by text NULL,
    created_at timestamptz NOT NULL DEFAULT now(),
    updated_at timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT plan_enabling_links_no_self CHECK (enabling_plan_pid <> parent_plan_pid),
    CONSTRAINT plan_enabling_links_version_nonblank CHECK (btrim(parent_version, E' \t\r\n') <> ''),
    CONSTRAINT plan_enabling_links_note_nonblank CHECK (note IS NULL OR btrim(note, E' \t\r\n') <> ''),
    CONSTRAINT plan_enabling_links_pair_unique UNIQUE (enabling_plan_pid, parent_plan_pid)
);

CREATE INDEX IF NOT EXISTS plan_enabling_links_parent
    ON plan_enabling_links (parent_plan_pid);
