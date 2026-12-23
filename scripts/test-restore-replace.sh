#!/bin/sh
# restore.sh -f must bring back exactly what the backup holds when a newer release has been at the database (AU-185): its new
# tables may refer to the old ones. Real databases, two of its own, which it drops; no other database is read or changed.
#
#   DB_URL=postgres://user:pass@host:5432/any scripts/test-restore-replace.sh
#
# DB_URL names a throwaway server: its role must be able to CREATE DATABASE. Needs pg_dump, pg_restore and psql of the server's version.
set -eu
HERE="$(cd "$(dirname "$0")" && pwd)"
: "${DB_URL:?set DB_URL to a throwaway server}"
case "$DB_URL" in *\?*) base="${DB_URL%%\?*}"; query="?${DB_URL#*\?}" ;; *) base="$DB_URL"; query="" ;; esac
name="ppm_replace_test_$$"
url="${base%/*}/$name$query"
admin="${base%/*}/postgres$query"
work=$(mktemp -d)
unset ARTIFACT_DIR PROJECT_PORTFOLIO_MANAGEMENT_ARTIFACT_DIR ARTIFACT_TAR_CMD ARTIFACT_UNTAR_CMD ARTIFACT_FIND_CMD RESTORE_FROM_STDIN
unset BACKUP_PASSPHRASE_FILE BACKUP_GPG_RECIPIENT PG_RESTORE PSQL PG_DUMP
cleanup() {
  status=$?
  trap - EXIT HUP INT TERM
  psql "$admin" -Xqc "drop database if exists $name with (force)" >/dev/null 2>&1 || echo "could not drop $name: drop it by hand" >&2
  rm -rf "$work"
  exit "$status"
}
fail() { echo "FAILED: $1" >&2; [ ! -f "$work/log" ] || cat "$work/log" >&2; exit 1; }
sql() { psql "$url" -XAtq -v ON_ERROR_STOP=1 -c "$1"; }
# The schema and the rows of every table, as text.
state() { pg_dump --no-owner --dbname="$url" | grep -vE '^.(un)?restrict '; }

psql "$admin" -Xqc "create database $name" || fail "cannot create a database"
trap cleanup EXIT
trap 'exit 1' HUP INT TERM

# The old release, with one of each kind of thing a migration makes.
sql "create type colour as enum ('red', 'green');
  create table plans (id bigserial primary key, pid uuid not null unique default gen_random_uuid(), name text not null, colour colour);
  create table tasks (id bigint generated always as identity primary key, plan_pid uuid not null references plans (pid), \"odd Name\" text);
  create view names as select name from plans;
  create function guard() returns trigger language plpgsql as \$\$ begin return new; end \$\$;
  create trigger plans_guard before update on plans for each row execute function guard();
  insert into plans (name, colour) values ('one', 'red'), ('two', 'green');
  insert into tasks (plan_pid, \"odd Name\") select pid, name from plans"
state > "$work/old"
DB_URL="$url" "$HERE/backup.sh" -o "$work/backups" > "$work/log" 2>&1 || fail "the backup failed"
backup="$(tail -1 "$work/log")"

# The newer release: tables that refer to old ones and that old ones refer to, a changed function, a new type, a new row.
upgrade() {
  sql "create type mood as enum ('good');
    create table ledgers (id bigserial primary key, plan_pid uuid not null references plans (pid) on delete restrict, mood mood);
    create table standalone (id int);
    alter table tasks add column ledger_id bigint references ledgers (id);
    create view ledger_names as select p.name from ledgers l join plans p on p.pid = l.plan_pid;
    create function count_of(plans) returns bigint language sql as 'select 1::bigint';
    create or replace function guard() returns trigger language plpgsql as \$\$ begin raise 'newer'; end \$\$;
    insert into plans (name) values ('three');
    insert into ledgers (plan_pid, mood) select pid, 'good' from plans"
}
upgrade
state > "$work/new"

# Without -f: refused, and nothing changed.
if "$HERE/restore.sh" "$backup" "$url" > "$work/log" 2>&1; then fail "restored over tables without -f"; fi
state | cmp -s - "$work/new" || fail "a refused restore changed the database"

# A dump that ends half way, with checksums that agree: rolled back.
cp -R "$backup" "$work/short"
size=$(wc -c < "$backup/db.dump")
dd if="$backup/db.dump" of="$work/short/db.dump" bs=1 count=$((size - 200)) 2>/dev/null
( cd "$work/short" && if command -v sha256sum >/dev/null 2>&1; then sha256sum db.dump MANIFEST; else shasum -a 256 db.dump MANIFEST; fi > SHA256SUMS )
if "$HERE/restore.sh" "$work/short" "$url" -f > "$work/log" 2>&1; then fail "a dump cut short was restored"; fi
grep -q 'the database is as it was' "$work/log" || fail "the failure did not say what became of the database"
state | cmp -s - "$work/new" || fail "a failed restore changed the database"

# With -f: exactly the old schema and rows, and the tables that go are named.
"$HERE/restore.sh" "$backup" "$url" -f > "$work/log" 2>&1 || fail "restore.sh -f failed over a newer release"
grep -q 'the backup does not have: ledgers standalone $' "$work/log" || fail "the newer tables were not named"
state > "$work/restored"
diff "$work/old" "$work/restored" > "$work/log" || fail "the restored database is not the one backed up"

# The same through standard input, as with the Compose stack; and the upgrade can be made again.
upgrade
RESTORE_FROM_STDIN=1 "$HERE/restore.sh" "$backup" "$url" -f > "$work/log" 2>&1 || fail "restore.sh -f failed from standard input"
state | cmp -s - "$work/old" || fail "the database restored from standard input is not the one backed up"
upgrade || fail "the upgrade cannot be made again after the restore"

# Somebody else's things outside `public` that depend on ours: refused and named, one by one, and nothing changes.
sql "create schema reporting;
  create table reporting.own (id int primary key, note text default 'x');
  create view reporting.own_notes as select note from reporting.own"
outside() { # <its name in the refusal> <how it is made> <how it is dropped>
  sql "$2"
  state > "$work/before"
  if "$HERE/restore.sh" "$backup" "$url" -f > "$work/log" 2>&1; then fail "restored, and dropped: $1"; fi
  grep -qxF "  $1" "$work/log" || fail "the refusal does not name: $1"
  [ "$(grep -c '^  ' "$work/log")" = 1 ] || fail "the refusal names more than: $1"
  state | cmp -s - "$work/before" || fail "a refused restore changed the database: $1"
  sql "$3"
}
outside "view reporting.v" "create view reporting.v as select name from public.plans" "drop view reporting.v"
outside "materialized view reporting.m" "create materialized view reporting.m as select id from public.plans; create unique index on reporting.m (id)" \
  "drop materialized view reporting.m"
outside "table constraint kept_plan_pid_fkey on reporting.kept" \
  "create table reporting.kept (id int, plan_pid uuid references public.plans (pid)); insert into reporting.kept values (1, null)" "drop table reporting.kept"
outside "table column reporting.painted.colour" "create table reporting.painted (id int, colour public.colour)" "drop table reporting.painted"
outside "function reporting.first(public.plans)" "create function reporting.first(public.plans) returns bigint language sql as 'select 1::bigint'" \
  "drop function reporting.first"
outside "trigger own_guard on reporting.own" "create trigger own_guard before update on reporting.own for each row execute function public.guard()" \
  "drop trigger own_guard on reporting.own"
outside "default value for reporting.own.id" "alter table reporting.own alter id set default nextval('public.plans_id_seq')" "alter table reporting.own alter id drop default"
outside "publication relation public.plans in publication replace_test" "create publication replace_test for table public.plans" "drop publication replace_test"
# What does not depend on ours is no reason to refuse, and stays.
"$HERE/restore.sh" "$backup" "$url" -f > "$work/log" 2>&1 || fail "refused for a schema that depends on nothing in public"
sql "select note from reporting.own_notes" > /dev/null || fail "the restore dropped another schema's view"
sql "set client_min_messages = warning; drop schema reporting cascade"
state | cmp -s - "$work/old" || fail "the database restored beside another schema is not the one backed up"
echo "RESTORE REPLACE TEST PASSED"
