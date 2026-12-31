DROP INDEX IF EXISTS plan_enabling_links_parent;
DROP TABLE IF EXISTS plan_enabling_links;

DROP INDEX IF EXISTS benefits_objective_pid;
ALTER TABLE benefits DROP COLUMN IF EXISTS objective_pid;
