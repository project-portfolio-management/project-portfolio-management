-- 20261219000132_dependency_successor_index (AU-118): a delete of a plan looks for the links that come into it, the second
-- time while it holds the plan. The only index begins with the other end, so every link was read.

CREATE INDEX IF NOT EXISTS plan_dependencies_successor ON plan_dependencies (successor_pid);
