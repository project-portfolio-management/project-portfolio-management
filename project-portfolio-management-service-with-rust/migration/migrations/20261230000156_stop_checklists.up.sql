-- OF-9: stop checklists on DP-5 stop decisions and dependant disposition tracking.

CREATE TABLE IF NOT EXISTS stop_checklists (
    id bigserial PRIMARY KEY,
    pid uuid NOT NULL UNIQUE,
    plan_pid uuid NOT NULL UNIQUE,
    decision_pid uuid NOT NULL,
    status text NOT NULL DEFAULT 'open',
    notify_list jsonb NOT NULL DEFAULT '[]'::jsonb,
    thanks_note text NULL,
    thanks_recorded_at timestamptz NULL,
    lessons_reviewed boolean NOT NULL DEFAULT FALSE,
    workforce_hold_ref text NULL,
    opened_by text NULL,
    completed_by text NULL,
    completed_at timestamptz NULL,
    created_at timestamptz NOT NULL DEFAULT now(),
    updated_at timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT stop_checklists_status_valid CHECK (status IN ('open', 'completed')),
    CONSTRAINT stop_checklists_notify_array CHECK (jsonb_typeof(notify_list) = 'array'),
    CONSTRAINT stop_checklists_thanks_nonblank CHECK (thanks_note IS NULL OR btrim(thanks_note, E' \t\r\n') <> ''),
    CONSTRAINT stop_checklists_hold_nonblank CHECK (workforce_hold_ref IS NULL OR btrim(workforce_hold_ref, E' \t\r\n') <> ''),
    CONSTRAINT stop_checklists_completed_consistent CHECK (
        (status = 'completed' AND completed_at IS NOT NULL)
        OR (status = 'open' AND completed_at IS NULL)
    ),
    CONSTRAINT stop_checklists_thanks_consistent CHECK (
        (thanks_note IS NULL AND thanks_recorded_at IS NULL)
        OR (thanks_note IS NOT NULL AND thanks_recorded_at IS NOT NULL)
    )
);

CREATE TABLE IF NOT EXISTS stop_checklist_dependants (
    id bigserial PRIMARY KEY,
    pid uuid NOT NULL UNIQUE,
    checklist_pid uuid NOT NULL REFERENCES stop_checklists(pid),
    plan_pid uuid NOT NULL,
    dependant_kind text NOT NULL,
    dependant_pid uuid NOT NULL,
    target_plan_pid uuid NOT NULL,
    label text NOT NULL,
    answer text NULL,
    answer_note text NULL,
    answered_by text NULL,
    answered_at timestamptz NULL,
    created_at timestamptz NOT NULL DEFAULT now(),
    updated_at timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT stop_dep_kind_valid CHECK (dependant_kind IN ('plan', 'gate', 'dependency')),
    CONSTRAINT stop_dep_label_nonblank CHECK (btrim(label, E' \t\r\n') <> ''),
    CONSTRAINT stop_dep_answer_valid CHECK (answer IS NULL OR answer IN ('released', 're_pointed', 'closed')),
    CONSTRAINT stop_dep_note_nonblank CHECK (answer_note IS NULL OR btrim(answer_note, E' \t\r\n') <> ''),
    CONSTRAINT stop_dep_answered_consistent CHECK (
        (answer IS NULL AND answered_at IS NULL)
        OR (answer IS NOT NULL AND answered_at IS NOT NULL)
    ),
    CONSTRAINT stop_dep_unique_target UNIQUE (checklist_pid, dependant_kind, dependant_pid)
);

CREATE INDEX IF NOT EXISTS stop_checklist_dependants_checklist
    ON stop_checklist_dependants (checklist_pid);

CREATE INDEX IF NOT EXISTS stop_checklist_dependants_plan
    ON stop_checklist_dependants (plan_pid);

CREATE OR REPLACE FUNCTION stop_checklists_completed_immutable() RETURNS trigger AS $$
BEGIN
    IF OLD.status = 'completed' THEN
        IF current_setting('ppm.audit_pseudonymise', true) = 'on'
           AND NEW.id IS NOT DISTINCT FROM OLD.id
           AND NEW.pid IS NOT DISTINCT FROM OLD.pid
           AND NEW.plan_pid IS NOT DISTINCT FROM OLD.plan_pid
           AND NEW.decision_pid IS NOT DISTINCT FROM OLD.decision_pid
           AND NEW.status IS NOT DISTINCT FROM OLD.status
           AND NEW.thanks_note IS NOT DISTINCT FROM OLD.thanks_note
           AND NEW.thanks_recorded_at IS NOT DISTINCT FROM OLD.thanks_recorded_at
           AND NEW.lessons_reviewed IS NOT DISTINCT FROM OLD.lessons_reviewed
           AND NEW.workforce_hold_ref IS NOT DISTINCT FROM OLD.workforce_hold_ref
           AND NEW.completed_at IS NOT DISTINCT FROM OLD.completed_at
           AND NEW.created_at IS NOT DISTINCT FROM OLD.created_at
           AND NEW.updated_at IS NOT DISTINCT FROM OLD.updated_at
        THEN
            RETURN NEW;
        END IF;
        RAISE EXCEPTION 'completed stop_checklists are immutable';
    END IF;
    RETURN NEW;
END;
$$ LANGUAGE plpgsql;

DROP TRIGGER IF EXISTS stop_checklists_no_edit_after_complete ON stop_checklists;
CREATE TRIGGER stop_checklists_no_edit_after_complete
    BEFORE UPDATE ON stop_checklists
    FOR EACH ROW EXECUTE FUNCTION stop_checklists_completed_immutable();

CREATE OR REPLACE FUNCTION stop_checklist_dependants_completed_immutable() RETURNS trigger AS $$
BEGIN
    IF EXISTS (
        SELECT 1 FROM stop_checklists c
        WHERE c.pid = OLD.checklist_pid AND c.status = 'completed'
    ) THEN
        IF current_setting('ppm.audit_pseudonymise', true) = 'on'
           AND NEW.id IS NOT DISTINCT FROM OLD.id
           AND NEW.pid IS NOT DISTINCT FROM OLD.pid
           AND NEW.checklist_pid IS NOT DISTINCT FROM OLD.checklist_pid
           AND NEW.plan_pid IS NOT DISTINCT FROM OLD.plan_pid
           AND NEW.dependant_kind IS NOT DISTINCT FROM OLD.dependant_kind
           AND NEW.dependant_pid IS NOT DISTINCT FROM OLD.dependant_pid
           AND NEW.target_plan_pid IS NOT DISTINCT FROM OLD.target_plan_pid
           AND NEW.label IS NOT DISTINCT FROM OLD.label
           AND NEW.answer IS NOT DISTINCT FROM OLD.answer
           AND NEW.answer_note IS NOT DISTINCT FROM OLD.answer_note
           AND NEW.answered_at IS NOT DISTINCT FROM OLD.answered_at
           AND NEW.created_at IS NOT DISTINCT FROM OLD.created_at
           AND NEW.updated_at IS NOT DISTINCT FROM OLD.updated_at
        THEN
            RETURN NEW;
        END IF;
        RAISE EXCEPTION 'dependants of a completed stop checklist are immutable';
    END IF;
    RETURN NEW;
END;
$$ LANGUAGE plpgsql;

DROP TRIGGER IF EXISTS stop_checklist_dependants_no_edit_after_complete ON stop_checklist_dependants;
CREATE TRIGGER stop_checklist_dependants_no_edit_after_complete
    BEFORE UPDATE ON stop_checklist_dependants
    FOR EACH ROW EXECUTE FUNCTION stop_checklist_dependants_completed_immutable();
