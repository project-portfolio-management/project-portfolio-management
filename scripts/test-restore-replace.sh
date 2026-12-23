#!/bin/sh
# restore.sh -f must bring back exactly what the backup holds when a newer release has been at the database (AU-185): its new
# tables may refer to the old ones. And it must lose nothing else: whatever somebody made outside `public` is named and the restore
# refused, with -f and without. Real databases, two of its own, which it drops; no other database is read or changed.
#
#   DB_URL=postgres://user:pass@host:5432/any scripts/test-restore-replace.sh
#
# DB_URL names a throwaway server: its role must be a superuser (it makes languages and the like). The server needs btree_gist.
# Needs pg_dump, pg_restore and psql of the server's version.
set -eu
HERE="$(cd "$(dirname "$0")" && pwd)"
: "${DB_URL:?set DB_URL to a throwaway server}"
case "$DB_URL" in *\?*) base="${DB_URL%%\?*}"; query="?${DB_URL#*\?}" ;; *) base="$DB_URL"; query="" ;; esac
name="ppm_replace_test_$$"
url="${base%/*}/$name$query"
empty="${base%/*}/${name}_empty$query"
admin="${base%/*}/postgres$query"
work=$(mktemp -d)
locker=""
unset ARTIFACT_DIR PROJECT_PORTFOLIO_MANAGEMENT_ARTIFACT_DIR ARTIFACT_TAR_CMD ARTIFACT_UNTAR_CMD ARTIFACT_FIND_CMD RESTORE_FROM_STDIN
unset BACKUP_PASSPHRASE_FILE BACKUP_GPG_RECIPIENT PG_RESTORE PSQL PG_DUMP
cleanup() {
  status=$?
  trap - EXIT HUP INT TERM
  [ -z "$locker" ] || kill "$locker" 2>/dev/null || true
  for d in "$name" "${name}_empty" "${name}_kept"; do
    psql "$admin" -Xqc "drop database if exists $d with (force)" >/dev/null 2>&1 || echo "could not drop $d: drop it by hand" >&2
  done
  psql "$admin" -Xqc "drop role if exists ${name}_plain" >/dev/null 2>&1 || echo "could not drop the role ${name}_plain: drop it by hand" >&2
  rm -rf "$work"
  exit "$status"
}
fail() { echo "FAILED: $1" >&2; [ ! -f "$work/log" ] || cat "$work/log" >&2; exit 1; }
sql() { psql "$url" -XAtq -v ON_ERROR_STOP=1 -c "$1"; }
# The schema and the rows of every table, as text.
state() { pg_dump --no-owner --dbname="${1:-$url}" | grep -vE '^.(un)?restrict '; }
# The server ends a stopped session a moment after its client has gone, and until then it may hold locks that `state` wants.
gone() {
  n=0
  until [ "$(psql "$admin" -XAtc "select count(*) from pg_stat_activity where datname = '$name' and backend_type = 'client backend'")" = 0 ]; do
    n=$((n + 1)); [ "$n" -lt 150 ] || fail "$1"; sleep 0.1
  done
}

trap cleanup EXIT
trap 'exit 1' HUP INT TERM
psql "$admin" -Xqc "create database $name template template0" || fail "cannot create a database"
psql "$admin" -Xqc "create database ${name}_empty template template0" || fail "cannot create a database"

# The old release, with one of each kind of thing a migration makes.
sql "create extension btree_gist;
  create table rooms (id int, days daterange, exclude using gist (id with =, days with &&));
  create type colour as enum ('red', 'green');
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

# The same dump, cut short within the rows. Made with --file: into standard output, pg_dump on Linux repeats its table of contents at the end,
# and a cut there loses nothing.
pg_dump --format=custom --no-owner --no-privileges --dbname="$url" --file="$work/whole.dump"
head -c $(($(wc -c < "$work/whole.dump") - 200)) "$work/whole.dump" > "$work/short.dump"
if pg_restore --file=/dev/null "$work/short.dump" 2> /dev/null; then fail "the dump cut short can still be read: this test shows nothing"; fi

# The newer release: tables that refer to old ones and that old ones refer to, a changed function, a new type, a new row.
upgrade() {
  sql "create type mood as enum ('good');
    create table ledgers (id bigserial primary key, plan_pid uuid not null references plans (pid) on delete restrict, mood mood);
    create table standalone (id int);
    alter table tasks add column ledger_id bigint references ledgers (id);
    create view ledger_names as select p.name from ledgers l join plans p on p.pid = l.plan_pid;
    create function count_of(plans) returns bigint language sql as 'select 1::bigint';
    create aggregate total(int) (sfunc = int4pl, stype = int);
    create aggregate rows(*) (sfunc = int8inc, stype = int8, initcond = '0');
    create aggregate middle(float8 order by anyelement) (sfunc = ordered_set_transition, stype = internal, finalfunc = percentile_disc_final, finalfunc_extra);
    create domain short as text check (length(value) < 9);
    create type span as range (subtype = int);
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
cp "$work/short.dump" "$work/short/db.dump"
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

# Stopped half way by a signal: it ends soon, says so, and the database is as it was.
state > "$work/new"
cat > "$work/slow" <<SH
#!/bin/sh
pg_restore "\$@" || exit 1
case "\$*" in *--file=-*) : > "$work/started"; exec sleep 25 ;; esac
SH
chmod +x "$work/slow"
PG_RESTORE="$work/slow" "$HERE/restore.sh" "$backup" "$url" -f > "$work/log" 2>&1 & restore=$!
n=0
until [ -e "$work/started" ]; do n=$((n + 1)); [ "$n" -lt 300 ] || fail "the slow restore did not start"; sleep 0.1; done
start=$(date +%s)
kill -TERM "$restore"
if wait "$restore"; then fail "a stopped restore ended well"; fi
[ $(($(date +%s) - start)) -lt 15 ] || fail "the signal did not stop the restore"
grep -q 'stopped by a signal; the database is as it was' "$work/log" || fail "a stopped restore did not say what became of the database"
gone "the session of a stopped restore stays"
state | cmp -s - "$work/new" || fail "a stopped restore changed the database"

# Stopped while it waits for somebody's lock: it ends soon as well, and leaves the queue for the lock.
psql "$url" -XAtq -c "begin; lock table plans in access share mode; select pg_sleep(60)" > /dev/null 2>&1 & locker=$!
waiting() { psql "$admin" -XAtc "select count(*) from pg_stat_activity where datname = '$name' and wait_event_type = 'Lock'"; }
soon() { # <expected number of sessions that wait for a lock> <what it means if they do not come to that>
  n=0; until [ "$(waiting)" = "$1" ]; do n=$((n + 1)); [ "$n" -lt 100 ] || fail "$2"; sleep 0.1; done
}
"$HERE/restore.sh" "$backup" "$url" -f > "$work/log" 2>&1 & restore=$!
soon 1 "the restore did not wait for the lock"
start=$(date +%s)
kill -TERM "$restore"
if wait "$restore"; then fail "a stopped restore ended well"; fi
[ $(($(date +%s) - start)) -lt 15 ] || fail "the signal did not stop a restore that waits for a lock"
grep -q 'stopped by a signal; nothing was restored' "$work/log" || fail "a stopped restore did not say what became of the database"
soon 0 "the stopped restore still waits for the lock"
psql "$admin" -XAtqc "select pg_terminate_backend(pid) from pg_stat_activity where datname = '$name'" > /dev/null
wait "$locker" 2> /dev/null || true
locker=""
gone "a session stays after it was ended"
state | cmp -s - "$work/new" || fail "a stopped restore changed the database"

# With files: a restore of the database that fails, over tables that exist, leaves the store alone.
mkdir -p "$work/store" "$work/source"
echo old > "$work/store/old"
echo new > "$work/source/new"
tar -czf "$work/short/artifacts.tar.gz" -C "$work/source" .
( cd "$work/short" && if command -v sha256sum >/dev/null 2>&1; then sha256sum ./*.*; else shasum -a 256 ./*.*; fi > "$work/sums" && mv "$work/sums" SHA256SUMS )
if ARTIFACT_FIND_CMD="find $work/store -mindepth 1" ARTIFACT_UNTAR_CMD="tar -C $work/store -xz" \
  "$HERE/restore.sh" "$work/short" "$url" -f > "$work/log" 2>&1; then fail "a dump cut short was restored"; fi
grep -q 'the database is as it was, and no file was restored' "$work/log" || fail "the failure did not say what became of the files"
[ "$(ls -A "$work/store")" = old ] || fail "a failed restore of the database changed the files"
state | cmp -s - "$work/new" || fail "a failed restore changed the database"

# What somebody made outside `public`, or in no schema: refused and named, and nothing changes.
refused() { # <its name in the refusal> <database> [-f]
  what="$1"; db="$2"; shift 2
  state "$db" > "$work/before"
  if "$HERE/restore.sh" "$backup" "$db" "$@" > "$work/log" 2>&1; then fail "restored over: $what"; fi
  grep -qxF "  $what" "$work/log" || fail "the refusal does not name: $what"
  grep -q 'nothing was restored' "$work/log" || fail "the refusal does not say that nothing was restored"
  state "$db" | cmp -s - "$work/before" || fail "a refused restore changed the database: $what"
}
# On both sides: with -f beside the service's tables, and without -f in a database that has no table in `public`.
outside() { # <its name in the refusal> <how it is made> <how it is dropped>
  sql "$2" > /dev/null; refused "$1" "$url" -f; sql "$3" > /dev/null
  psql "$empty" -XAtq -v ON_ERROR_STOP=1 -c "$2" > /dev/null; refused "$1" "$empty"; psql "$empty" -XAtq -v ON_ERROR_STOP=1 -c "$3" > /dev/null
}
hangs() { sql "$2"; refused "$1" "$url" -f; sql "$3"; }   # the same for what depends on the service's tables
outside "table reporting.own" "create schema reporting; create table reporting.own (id int, note text); insert into reporting.own values (1, 'x')" \
  "set client_min_messages = warning; drop schema reporting cascade"
outside "schema reporting" "create schema reporting" "drop schema reporting"
outside "sequence reporting.s" "create schema reporting; create sequence reporting.s" "drop sequence reporting.s; drop schema reporting"
outside "cast (boolean AS pg_catalog.date)" "create cast (boolean as date) with inout" "drop cast (boolean as date)"
outside "server far" "create foreign data wrapper away; create server far foreign data wrapper away" "drop server far; drop foreign data wrapper away"
outside "foreign-data wrapper away" "create foreign data wrapper away" "drop foreign data wrapper away"
outside "language ours" "create language ours handler plpgsql_call_handler" "drop language ours"
outside "function of access method function 1 (integer, pg_catalog.oid) of pg_catalog.integer_ops USING btree" \
  "alter operator family integer_ops using btree add function 1 (int4, oid) btint48cmp(int4, int8)" \
  "alter operator family integer_ops using btree drop function 1 (int4, oid)"
outside "publication replace_test" "create publication replace_test" "drop publication replace_test"
outside "large object 4711" "select lo_create(4711)" "select lo_unlink(4711)"
outside "extension pg_trgm" "create extension pg_trgm" "drop extension pg_trgm"
hangs "event trigger watching" "create function watched() returns event_trigger language plpgsql as 'begin end'; create event trigger watching on ddl_command_end execute function watched()" \
  "drop event trigger watching; drop function watched()"
sql "create schema reporting; create table reporting.own (id int primary key, note text)"
hangs "view reporting.v" "create view reporting.v as select name from public.plans" "drop view reporting.v"
hangs "table reporting.part" "create table public.whole (id int) partition by list (id); create table reporting.part partition of public.whole for values in (1)" \
  "drop table public.whole"
hangs "function reporting.first(public.plans)" "create function reporting.first(public.plans) returns bigint language sql as 'select 1::bigint'" \
  "drop function reporting.first"
hangs "publication replace_test" "create publication replace_test for table public.plans" "drop publication replace_test"
sql "drop schema reporting cascade" 2> /dev/null
# In `public` without a table: without -f that is not empty either.
for made in "view v:create view public.v as select 1 as one:view" "function f():create function public.f() returns int language sql as 'select 1':function" \
  "type t:create type public.t as enum ('a'):type" "sequence s:create sequence public.s:sequence"; do
  thing="${made%%:*}"; rest="${made#*:}"
  psql "$empty" -Xq -v ON_ERROR_STOP=1 -c "${rest%:*}"
  refused "${made##*:} public.${thing#* }" "$empty"
  psql "$empty" -Xq -v ON_ERROR_STOP=1 -c "drop $thing"
done
# What -f does not know how to drop is a refusal, not something left behind.
hangs "text search configuration public.words" "create text search configuration public.words (copy = simple)" "drop text search configuration public.words"

# The same schema in the backup: its newer rows are not replaced, with -f or without. A new database takes it, and so does a new one
# under the old name, with the old one kept, as the guide says.
sql "create schema reporting; create table reporting.own (id int primary key, note text); insert into reporting.own values (1, 'backed up')"
state > "$work/both"
DB_URL="$url" "$HERE/backup.sh" -o "$work/backups" > "$work/log" 2>&1 || fail "the backup failed"
own="$backup"; backup="$(tail -1 "$work/log")"
sql "insert into reporting.own values (2, 'newer'); alter table reporting.own add more int"
refused "table reporting.own" "$url" -f
refused "table reporting.own" "$url"
psql "$admin" -Xq -v ON_ERROR_STOP=1 -c "alter database $name rename to ${name}_kept" -c "create database $name template template0" || fail "cannot swap the database"
"$HERE/restore.sh" "$backup" "$url" > "$work/log" 2>&1 || fail "a new database under the old name was refused"
state | cmp -s - "$work/both" || fail "the new database is not the one backed up"
[ "$(psql "${base%/*}/${name}_kept$query" -XAtc 'select count(*) from reporting.own')" = 2 ] || fail "the old database was not kept"

# Large objects in the backup would end the one transaction half way.
large="$(sql "select lo_from_bytea(0, 'x')")"
DB_URL="$url" "$HERE/backup.sh" -o "$work/backups" > "$work/log" 2>&1 || fail "the backup failed"
if "$HERE/restore.sh" "$(tail -1 "$work/log")" "$empty" > "$work/log2" 2>&1; then fail "restored a backup with large objects"; fi
grep -q 'holds large objects.*nothing was restored' "$work/log2" || fail "the refusal does not name the large objects"
sql "select lo_unlink($large)" > /dev/null

# An extension that the backup has too is no reason to refuse, and stays.
backup="$own"
sql "drop schema reporting cascade" 2> /dev/null
"$HERE/restore.sh" "$backup" "$url" -f > "$work/log" 2>&1 || fail "refused for an extension that the backup has too"
state | cmp -s - "$work/old" || fail "the database restored beside its extension is not the one backed up"
psql "$empty" -Xqc "create extension btree_gist"
"$HERE/restore.sh" "$backup" "$empty" > "$work/log" 2>&1 || fail "a database with only the backup's extension was refused"
state "$empty" | cmp -s - "$work/old" || fail "the database restored into an empty one is not the one backed up"

# The limit in the guide: an extension that another role made, as the backup sets its comment. The failure is undone, and says so.
psql "$admin" -Xq -v ON_ERROR_STOP=1 -c "drop database ${name}_empty" -c "create role ${name}_plain" -c "create database ${name}_empty template template0 owner ${name}_plain"
psql "$empty" -Xqc "create extension btree_gist"
if PGOPTIONS="-c role=${name}_plain" "$HERE/restore.sh" "$backup" "$empty" > "$work/log" 2>&1; then fail "the guide's limit on another role's extension is out of date"; fi
grep -q 'must be owner of extension btree_gist' "$work/log" || fail "the restore failed for another reason"
grep -q 'the database is as it was, and no file was restored' "$work/log" || fail "a restore that was undone did not say so"
psql "$empty" -Xqc "drop extension btree_gist"
PGOPTIONS="-c role=${name}_plain" "$HERE/restore.sh" "$backup" "$empty" > "$work/log" 2>&1 || fail "a plain role could not restore into its own empty database"
state "$empty" | cmp -s - "$work/old" || fail "the database restored by a plain role is not the one backed up"
echo "RESTORE REPLACE TEST PASSED"
