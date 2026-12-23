#!/usr/bin/env bash
# Run plpgsql_check over every PL/pgSQL function in a migrated database (RE-28).
#
# The database must run the image in ci/postgres-plpgsql-check (PostgreSQL 19 with the extension) and have the service's
# migrations applied (`project-portfolio-management db migrate`). A function that is a trigger function is checked against
# the table of one of its triggers. The script fails on any finding except `performance` (an implicit cast on three
# functions at the first run, which no one has been asked to change), and says which function and what.
#
#   scripts/check-plpgsql.sh postgres://postgres:postgres@localhost:5433/ppm              # check every function
#   scripts/check-plpgsql.sh postgres://postgres:postgres@localhost:5433/ppm --self-test  # plant a broken function, see it found
set -euo pipefail

url="${1:?usage: scripts/check-plpgsql.sh <database-url> [--self-test]}"
mode="${2:-}"

check_sql=$(cat <<'SQL'
CREATE EXTENSION IF NOT EXISTS plpgsql_check;
DO $check$
DECLARE
  checked int;
  problems int;
  report text;
BEGIN
  SELECT count(*) INTO checked FROM pg_proc p JOIN pg_language l ON l.oid = p.prolang AND l.lanname = 'plpgsql'
   WHERE p.pronamespace = 'public'::regnamespace;
  SELECT count(*), string_agg(format('  %s: %s: %s', fn, level, message), E'\n') INTO problems, report
    FROM (
      SELECT p.oid::regprocedure AS fn, r.level, r.message
        FROM pg_proc p
        JOIN pg_language l ON l.oid = p.prolang AND l.lanname = 'plpgsql'
        LEFT JOIN LATERAL (SELECT tgrelid FROM pg_trigger WHERE tgfoid = p.oid LIMIT 1) t ON true
        CROSS JOIN LATERAL plpgsql_check_function_tb(
          p.oid, coalesce(t.tgrelid, 0), fatal_errors => false, extra_warnings => true, security_warnings => true) r
       WHERE p.pronamespace = 'public'::regnamespace AND r.level <> 'performance'
    ) f;
  IF problems > 0 THEN
    RAISE EXCEPTION E'plpgsql_check found % problem(s) in % function(s):\n%', problems, checked, report;
  END IF;
  RAISE NOTICE 'plpgsql_check: % function(s) checked, no problems', checked;
END
$check$;
SQL
)

if [ "$mode" = "--self-test" ]; then
  planted=$(cat <<'SQL'
BEGIN;
CREATE TABLE zz_plpgsql_check_probe (a int);
CREATE FUNCTION zz_plpgsql_check_bad() RETURNS trigger LANGUAGE plpgsql AS $f$ BEGIN NEW.no_such_column := 1; RETURN NEW; END $f$;
CREATE TRIGGER zz_probe BEFORE INSERT ON zz_plpgsql_check_probe FOR EACH ROW EXECUTE FUNCTION zz_plpgsql_check_bad();
SQL
)
  if out=$(printf '%s\n%s\nROLLBACK;\n' "$planted" "$check_sql" | psql "$url" -X -v ON_ERROR_STOP=1 2>&1); then
    echo "self-test FAILED: a function that assigns to a column that does not exist was not reported" >&2
    echo "$out" >&2
    exit 1
  fi
  if ! grep -q 'zz_plpgsql_check_bad' <<<"$out"; then
    echo "self-test FAILED: the check failed, but not for the planted function" >&2
    echo "$out" >&2
    exit 1
  fi
  echo "self-test: ok (a planted broken trigger function was found, and rolled back)"
  exit 0
fi

printf '%s\n' "$check_sql" | psql "$url" -X -v ON_ERROR_STOP=1 2>&1 | sed -e 's/^psql:<stdin>:[0-9]*: //'
