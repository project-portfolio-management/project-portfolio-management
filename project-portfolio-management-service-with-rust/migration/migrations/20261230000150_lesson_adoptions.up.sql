-- OF-15: plans record whether they adopted, adapted, or rejected a lesson from another plan.
CREATE TABLE IF NOT EXISTS lesson_adoptions (
    id BIGSERIAL PRIMARY KEY,
    pid UUID NOT NULL UNIQUE,
    plan_pid UUID NOT NULL,
    lesson_pid UUID NOT NULL,
    outcome TEXT NOT NULL CHECK (outcome IN ('adopted', 'adapted', 'not_suitable_because')),
    note TEXT NULL,
    recorded_by TEXT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    CONSTRAINT lesson_adoptions_not_suitable_needs_note
        CHECK (outcome <> 'not_suitable_because' OR (note IS NOT NULL AND length(btrim(note, E' \t\r\n')) > 0))
);

CREATE UNIQUE INDEX IF NOT EXISTS lesson_adoptions_plan_lesson
    ON lesson_adoptions (plan_pid, lesson_pid);
CREATE INDEX IF NOT EXISTS lesson_adoptions_lesson
    ON lesson_adoptions (lesson_pid);
