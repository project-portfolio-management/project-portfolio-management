-- OF-11: consultation records on a plan ("what we heard, what we decided").

CREATE TABLE IF NOT EXISTS consultations (
    id bigserial PRIMARY KEY,
    pid uuid NOT NULL UNIQUE,
    plan_pid uuid NOT NULL,
    question text NOT NULL,
    groups jsonb NOT NULL DEFAULT '[]'::jsonb,
    status text NOT NULL DEFAULT 'open',
    opened_by text NULL,
    closed_by text NULL,
    closed_at timestamptz NULL,
    created_at timestamptz NOT NULL DEFAULT now(),
    updated_at timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT consultations_question_nonblank CHECK (btrim(question, E' \t\r\n') <> ''),
    CONSTRAINT consultations_groups_array CHECK (jsonb_typeof(groups) = 'array'),
    CONSTRAINT consultations_status_valid CHECK (status IN ('open', 'closed')),
    CONSTRAINT consultations_closed_consistent CHECK (
        (status = 'closed' AND closed_at IS NOT NULL)
        OR (status = 'open' AND closed_at IS NULL)
    )
);

CREATE INDEX IF NOT EXISTS consultations_plan
    ON consultations (plan_pid);

CREATE TABLE IF NOT EXISTS consultation_themes (
    id bigserial PRIMARY KEY,
    pid uuid NOT NULL UNIQUE,
    consultation_pid uuid NOT NULL REFERENCES consultations(pid),
    plan_pid uuid NOT NULL,
    theme text NOT NULL,
    answer text NULL,
    answer_detail text NULL,
    answered_by text NULL,
    answered_at timestamptz NULL,
    created_at timestamptz NOT NULL DEFAULT now(),
    updated_at timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT consultation_themes_theme_nonblank CHECK (btrim(theme, E' \t\r\n') <> ''),
    CONSTRAINT consultation_themes_answer_valid CHECK (
        answer IS NULL OR answer IN ('changed', 'not_changed_because', 'still_open')
    ),
    CONSTRAINT consultation_themes_detail_nonblank CHECK (
        answer_detail IS NULL OR btrim(answer_detail, E' \t\r\n') <> ''
    ),
    CONSTRAINT consultation_themes_not_changed_has_reason CHECK (
        answer IS DISTINCT FROM 'not_changed_because'
        OR (answer_detail IS NOT NULL AND btrim(answer_detail, E' \t\r\n') <> '')
    ),
    CONSTRAINT consultation_themes_answered_consistent CHECK (
        (answer IS NULL AND answered_at IS NULL)
        OR (answer IS NOT NULL AND answered_at IS NOT NULL)
    )
);

CREATE INDEX IF NOT EXISTS consultation_themes_consultation
    ON consultation_themes (consultation_pid);

CREATE INDEX IF NOT EXISTS consultation_themes_plan
    ON consultation_themes (plan_pid);

CREATE OR REPLACE FUNCTION consultations_closed_immutable() RETURNS trigger AS $$
BEGIN
    IF TG_OP = 'DELETE' THEN
        IF OLD.status = 'closed' AND current_setting('ppm.retention_purge', true) IS DISTINCT FROM 'on' THEN
            RAISE EXCEPTION 'closed consultations cannot be deleted';
        END IF;
        RETURN OLD;
    END IF;
    IF OLD.status = 'open' AND NEW.status = 'closed' THEN
        IF EXISTS (
            SELECT 1 FROM consultation_themes
            WHERE consultation_pid = NEW.pid AND answer IS NULL
        ) THEN
            RAISE EXCEPTION 'cannot close consultation while themes remain unanswered';
        END IF;
        RETURN NEW;
    END IF;
    IF OLD.status = 'closed' THEN
        IF current_setting('ppm.audit_pseudonymise', true) = 'on'
           AND NEW.id IS NOT DISTINCT FROM OLD.id
           AND NEW.pid IS NOT DISTINCT FROM OLD.pid
           AND NEW.plan_pid IS NOT DISTINCT FROM OLD.plan_pid
           AND NEW.question IS NOT DISTINCT FROM OLD.question
           AND NEW.status IS NOT DISTINCT FROM OLD.status
           AND NEW.closed_at IS NOT DISTINCT FROM OLD.closed_at
           AND NEW.created_at IS NOT DISTINCT FROM OLD.created_at
           AND NEW.updated_at IS NOT DISTINCT FROM OLD.updated_at
           AND (
               SELECT jsonb_agg(e - 'group' ORDER BY ord)
               FROM jsonb_array_elements(NEW.groups) WITH ORDINALITY AS t(e, ord)
           ) IS NOT DISTINCT FROM (
               SELECT jsonb_agg(e - 'group' ORDER BY ord)
               FROM jsonb_array_elements(OLD.groups) WITH ORDINALITY AS t(e, ord)
           )
        THEN
            RETURN NEW;
        END IF;
        RAISE EXCEPTION 'closed consultations are immutable';
    END IF;
    RETURN NEW;
END;
$$ LANGUAGE plpgsql;

DROP TRIGGER IF EXISTS consultations_no_edit_after_close ON consultations;
CREATE TRIGGER consultations_no_edit_after_close
    BEFORE UPDATE OR DELETE ON consultations
    FOR EACH ROW EXECUTE FUNCTION consultations_closed_immutable();

CREATE OR REPLACE FUNCTION consultation_themes_closed_immutable() RETURNS trigger AS $$
BEGIN
    IF TG_OP = 'INSERT' THEN
        IF EXISTS (
            SELECT 1 FROM consultations c
            WHERE c.pid = NEW.consultation_pid AND c.status = 'closed'
        ) THEN
            RAISE EXCEPTION 'cannot add themes to a closed consultation';
        END IF;
        RETURN NEW;
    END IF;
    IF TG_OP = 'DELETE' THEN
        IF EXISTS (
            SELECT 1 FROM consultations c
            WHERE c.pid = OLD.consultation_pid AND c.status = 'closed'
        ) AND current_setting('ppm.retention_purge', true) IS DISTINCT FROM 'on' THEN
            RAISE EXCEPTION 'themes of a closed consultation cannot be deleted';
        END IF;
        RETURN OLD;
    END IF;
    IF EXISTS (
        SELECT 1 FROM consultations c
        WHERE c.pid IN (OLD.consultation_pid, NEW.consultation_pid) AND c.status = 'closed'
    ) THEN
        IF current_setting('ppm.audit_pseudonymise', true) = 'on'
           AND NEW.id IS NOT DISTINCT FROM OLD.id
           AND NEW.pid IS NOT DISTINCT FROM OLD.pid
           AND NEW.consultation_pid IS NOT DISTINCT FROM OLD.consultation_pid
           AND NEW.plan_pid IS NOT DISTINCT FROM OLD.plan_pid
           AND NEW.theme IS NOT DISTINCT FROM OLD.theme
           AND NEW.answer IS NOT DISTINCT FROM OLD.answer
           AND NEW.answer_detail IS NOT DISTINCT FROM OLD.answer_detail
           AND NEW.answered_at IS NOT DISTINCT FROM OLD.answered_at
           AND NEW.created_at IS NOT DISTINCT FROM OLD.created_at
           AND NEW.updated_at IS NOT DISTINCT FROM OLD.updated_at
        THEN
            RETURN NEW;
        END IF;
        RAISE EXCEPTION 'themes of a closed consultation are immutable';
    END IF;
    RETURN NEW;
END;
$$ LANGUAGE plpgsql;

DROP TRIGGER IF EXISTS consultation_themes_no_edit_after_close ON consultation_themes;
CREATE TRIGGER consultation_themes_no_edit_after_close
    BEFORE INSERT OR UPDATE OR DELETE ON consultation_themes
    FOR EACH ROW EXECUTE FUNCTION consultation_themes_closed_immutable();
