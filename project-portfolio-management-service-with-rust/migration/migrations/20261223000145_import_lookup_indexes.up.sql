-- 20261223000145_import_lookup_indexes (AU-136): an import looks for the plan of each row by an identifier, or by its owner and
-- code, or by its name, and each time every plan was read.
--
-- The hash indexes have no longest value, as a B-tree has: a name, a code and an owner may be 1024 characters each.

CREATE INDEX IF NOT EXISTS plans_identifiers ON plans USING gin ((data->'identifiers') jsonb_path_ops) WHERE deleted_at IS NULL;
CREATE INDEX IF NOT EXISTS plans_code ON plans USING hash ((data->>'code')) WHERE deleted_at IS NULL;
CREATE INDEX IF NOT EXISTS plans_name ON plans USING hash (name) WHERE deleted_at IS NULL;
