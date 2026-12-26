#!/bin/sh
# Restore a backup made by scripts/backup.sh into a database (and artifact directory).
#
#   scripts/restore.sh BACKUP_DIR TARGET_DB_URL [-a ARTIFACT_DIR] [-f]
#
# Verifies SHA256SUMS first and refuses to continue on any mismatch. Both destinations are checked, and the
# artifact archive is unpacked into a staging directory inside ARTIFACT_DIR, before the database is touched; the
# files replace what is there only after the database has been restored. The database part is one transaction.
#
# THE RULE FOR THE DATABASE (AU-185). It must be empty: nothing in it that somebody made, in any schema or in none (a cast, a server, a
# publication). -f allows one thing more, what is in the `public` schema, which is where the service keeps all it has: that is dropped,
# every table, view, sequence, function and type, those the backup does not have included, and the backup put there. Anything else is
# named and the restore refused: restore into a new database instead. Two things may be there in both cases: default privileges, and an extension
# that the backup has too and that keeps no tables. Such an extension stays as it is. Nothing is dropped to make room for the backup but
# by this rule, so whatever clashes fails, and the transaction is rolled back.
#
# The target database must exist (createdb), and the restoring role needs to create tables and to own what -f drops. Stopped by a
# signal, or failed, the script says what state it leaves.
#
# Environment: PG_RESTORE, PSQL override the commands (see scripts/backup.sh).
# ARTIFACT_UNTAR_CMD reads the gzip tar on stdin and unpacks it where the service
# expects it (the api image is FROM scratch with no tar; mount the volume in a helper container):
#   "podman run --rm -i --read-only --cap-drop=ALL --security-opt=no-new-privileges --user 1000:1000 -v project-portfolio-management_ppm-artifacts:/artifacts --entrypoint tar project-portfolio-management-postgres:local -C /artifacts -xz"
# it is instead of -a (both together are refused), and must delete nothing. ARTIFACT_FIND_CMD is the `find` command that lists what is there
#   "podman run --rm --read-only --cap-drop=ALL --security-opt=no-new-privileges --user 1000:1000 -v project-portfolio-management_ppm-artifacts:/artifacts --entrypoint find project-portfolio-management-postgres:local /artifacts -mindepth 1"
# holds anything is refused, and so is one that cannot be looked at. With -f the same command runs again with -delete, once the
# database is restored, and once more to see that nothing is left; with -f and no ARTIFACT_FIND_CMD the old files stay beside the restored ones.
# With the compose overrides pg_restore must read the dump from stdin
# (PG_RESTORE="podman compose exec -T postgres pg_restore" and RESTORE_FROM_STDIN=1).
# An encrypted backup (db.dump.gpg, see scripts/backup.sh) is decrypted into a private temporary
# directory that is removed on exit: set BACKUP_PASSPHRASE_FILE for a passphrase backup; a
# public-key backup needs the private key in the gpg keyring. A wrong key fails before the database
# is touched.
# Stop the service before restoring over a live database.
set -eu

[ $# -ge 2 ] || { echo "usage: $0 BACKUP_DIR TARGET_DB_URL [-a ARTIFACT_DIR] [-f]" >&2; exit 2; }
DIR="$1"; TARGET="$2"; shift 2
ARTIFACTS_OUT=""; FORCE=0
while getopts "a:f" opt; do
  case "$opt" in
    a) ARTIFACTS_OUT="$OPTARG" ;;
    f) FORCE=1 ;;
    *) exit 2 ;;
  esac
done
PG_RESTORE="${PG_RESTORE:-pg_restore}"
PSQL="${PSQL:-psql}"

PLAIN=""; STAGE=""; MARK=""; CHILD=""; FEED=""; SAID=""; ENDED=""
AT=nothing   # how far it has come: nothing, database, files
where() {
  case "$AT" in
    nothing) echo "nothing was restored" ;;
    database)
      if grep -qs '^ppm-committed$' "$MARK/out"; then echo "the database is restored, and no file was"
      # Status 3 is psql's for a statement that failed, the commit included: the server answered, and undid the transaction.
      elif [ ! -e "$MARK/whole" ] || [ "$ENDED" = 3 ]; then echo "the database is as it was, and no file was restored"
      else echo "the end of the database's restore was sent and no answer came: look whether it holds the backup. No file was restored"; fi ;;
    files) echo "the database is restored, but the files are not, or only in part, and old ones may be left or gone: mend the cause and run it again with -f" ;;
  esac
}
die() { SAID=1; echo "restore: $1; $(where)" >&2; exit 1; }
cleanup() {
  status=$?
  trap - EXIT HUP INT TERM
  [ -z "$FEED" ] || kill "$FEED" 2>/dev/null || true
  [ "$status" = 0 ] || [ -n "$SAID" ] || echo "restore: failed; $(where)" >&2
  [ -z "$PLAIN" ] || rm -rf "$PLAIN"
  [ -z "$MARK" ] || rm -rf "$MARK"
  [ -z "$STAGE" ] || rm -rf "$STAGE"
  exit "$status"
}
# A shell answers a signal only between commands, so the long steps run beside it (CHILD) and it waits for them. Without its psql
# the database's transaction ends undone.
stopped() {
  trap '' HUP INT TERM
  for p in $CHILD $FEED; do kill "$p" 2>/dev/null || true; wait "$p" 2>/dev/null || true; done
  die "stopped by a signal"
}
trap cleanup EXIT
trap stopped HUP INT TERM

sha256check() { if command -v sha256sum >/dev/null 2>&1; then sha256sum -c "$@"; else shasum -a 256 -c "$@"; fi; }

[ -f "$DIR/SHA256SUMS" ] || { echo "restore: $DIR has no SHA256SUMS; not a backup" >&2; exit 1; }
[ -z "$ARTIFACTS_OUT" ] || [ -z "${ARTIFACT_UNTAR_CMD:-}" ] || die "refusing: both -a and ARTIFACT_UNTAR_CMD say where the files go; give one (unset ARTIFACT_UNTAR_CMD ARTIFACT_FIND_CMD)"
BACKUP="$(cd "$DIR" && pwd -P)"
inside="refusing: the backup is inside the artifact store, which -f empties; move the backup out of it"
if [ -d "$ARTIFACTS_OUT" ]; then
  up="$BACKUP"   # each directory above the backup, compared as a directory, not by its name
  until [ "$up" -ef "$ARTIFACTS_OUT" ]; do
    [ "$up" != / ] || { up=""; break; }
    up="$(dirname "$up")"
  done
  [ -z "$up" ] || die "$inside"
fi
echo "verifying checksums ..."
( cd "$DIR" && sha256check SHA256SUMS ) >/dev/null || { echo "restore: CHECKSUM MISMATCH in $DIR; refusing" >&2; exit 1; }

if [ -f "$DIR/db.dump.gpg" ]; then
  command -v gpg >/dev/null 2>&1 || { echo "restore: the backup is encrypted and gpg is not installed" >&2; exit 1; }
  umask 077
  PLAIN="$(mktemp -d)"
  decrypt() {
    if [ -n "${BACKUP_PASSPHRASE_FILE:-}" ]; then
      gpg --batch --yes --quiet --pinentry-mode loopback --passphrase-file "$BACKUP_PASSPHRASE_FILE" -o "$2" --decrypt "$1"
    else
      gpg --batch --yes --quiet -o "$2" --decrypt "$1"
    fi
  }
  echo "decrypting ..."
  decrypt "$DIR/db.dump.gpg" "$PLAIN/db.dump" 2>/dev/null \
    || { echo "restore: cannot decrypt the backup (wrong or missing key or passphrase)" >&2; exit 1; }
  if [ -f "$DIR/artifacts.tar.gz.gpg" ]; then
    decrypt "$DIR/artifacts.tar.gz.gpg" "$PLAIN/artifacts.tar.gz" 2>/dev/null \
      || { echo "restore: cannot decrypt the artifact archive" >&2; exit 1; }
  fi
  DIR_DATA="$PLAIN"
else
  DIR_DATA="$DIR"
fi

# pg_restore with the dump as its input, and the given options.
dump_to() {
  if [ "${RESTORE_FROM_STDIN:-0}" = 1 ]; then $PG_RESTORE "$@" < "$DIR_DATA/db.dump"; else $PG_RESTORE "$@" "$DIR_DATA/db.dump"; fi
}

MARK="$(mktemp -d)"
dump_to --list > "$MARK/list" || die "cannot read the dump"
# For large objects pg_restore writes a transaction of its own into the SQL, and its commit would end ours half way. The service makes none.
if grep -qE '^[0-9]+; [0-9]+ [0-9]+ BLOB' "$MARK/list"; then
  die "refusing: the backup holds large objects; use pg_restore --single-transaction on a new, empty database (operations/backup-and-restore.md)"
fi
# Every database has plpgsql; after pg_upgrade it can look like one that somebody added.
extensions="'plpgsql'$(sed -n "s/^[0-9]*; [0-9]* [0-9]* EXTENSION - \([A-Za-z0-9_-]*\) .*/,'\1'/p" "$MARK/list" | tr -d '\n')"

# The rule above, as one statement that fails unless it is kept. What counts as made by somebody is every row of every catalogue with a
# number that initdb does not give (16384 and up), so there is no list of kinds to forget one in. A thing belongs to an extension, or to
# `public`, if it is in it or hangs on something that does (an index, a trigger, a row type). After the drops, exactly what belongs to
# the extensions must be left.
guard() {
  echo "set local client_min_messages = warning;"
  # A restore that is stopped while it waits for a lock leaves the queue too (from the next statement on). Not every server can look for that.
  echo "do \$do\$ begin perform set_config('client_connection_check_interval', '2s', true); exception when others then null; end \$do\$;"
  echo "do \$do\$ declare force boolean := $1 = 1; extensions text[] := array[$extensions];"
  cat <<'SQL'
  catalogues text; seen record; before text; s text; statements text[];
begin
  select string_agg(format('select %s::oid as c, oid as o, %s as ns from pg_catalog.%I where %s',
      case when c.relname = 'pg_largeobject_metadata' then 'pg_largeobject'::regclass::oid else c.oid end,
      coalesce((select quote_ident(n.attname) from pg_attribute n where n.attrelid = c.oid and n.attname like '%namespace' and n.atttypid = 'oid'::regtype
        and c.relname <> 'pg_extension'), '0::oid'), c.relname,
      case when c.relname = 'pg_largeobject_metadata' then 'true' when c.relname = 'pg_subscription'
        then 'subdbid = (select d.oid from pg_catalog.pg_database d where d.datname = current_database())' else 'oid >= 16384' end), ' union all ')
    into catalogues from pg_class c where c.relnamespace = 'pg_catalog'::regnamespace and c.relkind = 'r'
      and exists (select from pg_attribute a where a.attrelid = c.oid and a.attname = 'oid')
      and (not c.relisshared or c.relname = 'pg_subscription')
      -- The values of an enum go with it, a user mapping with its server; default privileges are not touched and lose nothing.
      and c.relname not in ('pg_enum', 'pg_user_mapping', 'pg_default_acl');
  for round in 1..2 loop
    execute 'with recursive made as materialized (' || catalogues || '), there as materialized (
        select m.* from made m left join pg_namespace n on n.oid = case when m.c = ''pg_namespace''::regclass then m.o else m.ns end
          where n.nspname is null or (n.nspname !~ ''^pg_(toast_)?temp_'' and n.nspname <> ''pg_toast'' and not (n.nspname = ''public'' and m.c = ''pg_namespace''::regclass))
      ), part as materialized (
        select distinct classid as c, objid as o, refclassid as rc, refobjid as ro, deptype from pg_depend where deptype in (''a'', ''i'', ''P'', ''S'', ''e'')
      ), of_extension as (
        select t.c, t.o from there t join pg_extension e on t.c = ''pg_extension''::regclass and e.oid = t.o where e.extname = any ($1) and not exists (
          select from part p join pg_class r on p.c = ''pg_class''::regclass and r.oid = p.o where p.rc = t.c and p.ro = t.o and r.relkind in (''r'', ''p'', ''f'', ''m'', ''S''))
        union select p.c, p.o from of_extension x join part p on p.rc = x.c and p.ro = x.o
      ), of_public as (
        select t.c, t.o from there t where $2 and t.ns = ''public''::regnamespace and not exists (select from of_extension x where x.c = t.c and x.o = t.o)
        union select p.c, p.o from of_public x join part p on p.rc = x.c and p.ro = x.o and p.deptype <> ''e'' join there t on t.c = p.c and t.o = p.o and t.ns = 0
      ), other as materialized (
        select t.c, t.o from there t where not exists (select from of_extension x where x.c = t.c and x.o = t.o)
          and not exists (select from of_public x where x.c = t.c and x.o = t.o)
      ), top as (
        select i.type || '' '' || i.identity as name from other t cross join lateral pg_identify_object(t.c, t.o, 0) i where not exists (
          select from part p join other h on h.c = p.rc and h.o = p.ro where p.c = t.c and p.o = t.o and (h.c, h.o) <> (t.c, t.o))
      )
      select (select count(*) from other) as others, (select count(*) from top) as tops,
        (select string_agg(''  '' || name, E''\n'' order by name) from (select distinct name from top order by name limit 20) first) as names,
        (select string_agg(x.c || ''/'' || x.o, '' '' order by x.c, x.o) from of_extension x join there t on t.c = x.c and t.o = x.o) as kept'
      into seen using extensions, force and round = 1;
    if seen.others > 0 then
      raise exception E'ppm-%\n%', case round when 1 then 'refused' else 'left' end, coalesce(seen.names, '  (things that belong to one another)')
        || case when seen.tops > 20 then format(E'\n  and %s more', seen.tops - 20) else '' end;
    end if;
    if round = 2 and seen.kept is distinct from before then
      raise exception E'ppm-left\n  something that belongs to an extension would go too';
    end if;
    exit when not force;
    before := seen.kept;
    if round = 1 then
      select array_agg(statement order by place) into statements from (
        select case when c.relkind in ('r', 'p') then 1 else 2 end as place, format('drop %s if exists public.%I cascade',
            case c.relkind when 'v' then 'view' when 'm' then 'materialized view' when 'f' then 'foreign table'
              when 'S' then 'sequence' else 'table' end, c.relname) as statement
          from pg_class c where c.relnamespace = 'public'::regnamespace and c.relkind in ('r', 'p', 'v', 'm', 'f', 'S')
            and not exists (select from pg_depend d where d.classid = 'pg_class'::regclass and d.objid = c.oid and d.deptype = 'e')
        union all
        select 3, format('drop %s if exists public.%I(%s) cascade', case p.prokind when 'a' then 'aggregate' else 'routine' end, p.proname,
            case when p.prokind = 'a' and p.pronargs = 0 then '*' else pg_get_function_identity_arguments(p.oid) end)
          from pg_proc p where p.pronamespace = 'public'::regnamespace
            and not exists (select from pg_depend d where d.classid = 'pg_proc'::regclass and d.objid = p.oid and d.deptype in ('e', 'i'))
        union all
        select 4, format('drop type if exists public.%I cascade', t.typname)
          from pg_type t left join pg_class c on c.oid = t.typrelid where t.typnamespace = 'public'::regnamespace
            and (t.typtype in ('d', 'e', 'r') or (t.typtype = 'c' and c.relkind = 'c'))
            and not exists (select from pg_depend d where d.classid = 'pg_type'::regclass and d.objid = t.oid and d.deptype = 'e')
      ) as everything;
      foreach s in array coalesce(statements, '{}') loop execute s; end loop;
    end if;
  end loop;
end $do$;
SQL
}
# A dump without privileges gives PUBLIC the right to run every function again. The outbox's trigger functions run with their
# owner's rights and are for their owner alone, as migration 20261219000133 leaves them. Nobody else's function is touched.
close_outbox() {
  cat <<'SQL'
do $do$ declare f regprocedure; begin
  for f in select p.oid::regprocedure from pg_proc p where p.proname in ('axa_outbox_owe', 'axa_outbox_follow')
    and p.pronamespace = 'public'::regnamespace and pg_get_userbyid(p.proowner) = current_user loop
    execute format('revoke all on function %s from public', f);
  end loop; end $do$;
SQL
}
# Only beside the script: "exec" makes it the process that a signal is passed on to.
to_database() { exec $PSQL "$TARGET" -X -q -v ON_ERROR_STOP=1 -o /dev/null; }

# Rehearse the check and the drops and undo them, so that a refusal comes before anything else is done.
{ printf '\\set VERBOSITY terse\nbegin;\n'; guard "$FORCE"; echo 'rollback;'; } > "$MARK/rehearsal"
to_database < "$MARK/rehearsal" 2> "$MARK/why" & CHILD=$!   # beside the script: it may wait for somebody's lock
wait "$CHILD" || {
  CHILD=""
  case "$(cat "$MARK/why")" in
    *ppm-refused*)
      if [ "$FORCE" = 1 ]; then
        echo "restore: refusing: -f replaces what is in the public schema, and the database also holds (or the backup lacks the extension):" >&2
      else echo "restore: refusing: the database is not empty; it holds:" >&2; fi
      sed '/ppm-refused/d' "$MARK/why" >&2
      if [ "$FORCE" = 1 ]; then die "restore into a new, empty database instead"
      else die "restore into a new, empty database, or use -f to replace what is in the public schema"; fi ;;
    *ppm-left*)
      echo "restore: refusing: -f cannot clear the public schema of:" >&2
      sed '/ppm-left/d' "$MARK/why" >&2
      die "restore into a new, empty database instead" ;;
    *) cat "$MARK/why" >&2; die "the database cannot be looked at, or not cleared" ;;
  esac
}
CHILD=""

# The artifacts, checked before the database is touched (a restore must not stop half way).
ARCHIVE="$DIR_DATA/artifacts.tar.gz"
[ -f "$ARCHIVE" ] || ARCHIVE=""
if [ -n "$ARCHIVE" ] && [ -n "${ARTIFACT_UNTAR_CMD:-}" ]; then
  tar -tzf "$ARCHIVE" >/dev/null || die "cannot read the artifact archive"
  if [ -n "${ARTIFACT_FIND_CMD:-}" ]; then
    # Also with -f: a command that cannot run now would leave the files undone after the database.
    there="$($ARTIFACT_FIND_CMD < /dev/null)" || die "ARTIFACT_FIND_CMD failed"
    # The command's paths may be a container's, so the backup is known by its own name.
    ! printf '%s\n' "$there" | grep -qF "/$(basename "$BACKUP")/SHA256SUMS" || die "$inside"
    [ -z "$there" ] || [ "$FORCE" = 1 ] || die "the artifact store is not empty; use -f to replace its contents"
  else
    [ "$FORCE" = 1 ] || die "ARTIFACT_UNTAR_CMD needs ARTIFACT_FIND_CMD, to see that the store is empty (or -f)"
    echo "note: without ARTIFACT_FIND_CMD nothing is deleted: old files stay beside the restored ones" >&2
  fi
elif [ -n "$ARCHIVE" ] && [ -n "$ARTIFACTS_OUT" ]; then
  if [ -e "$ARTIFACTS_OUT" ] && [ ! -d "$ARTIFACTS_OUT" ]; then die "artifact destination $ARTIFACTS_OUT is not a directory"; fi
  if [ -d "$ARTIFACTS_OUT" ]; then
    there="$(find "$ARTIFACTS_OUT/" -mindepth 1 -maxdepth 1)" || die "cannot look into $ARTIFACTS_OUT"
    [ -z "$there" ] || [ "$FORCE" = 1 ] || die "artifact directory $ARTIFACTS_OUT is not empty; use -f to replace its contents"
  fi
  mkdir -p "$ARTIFACTS_OUT"
  STAGE="$(mktemp -d "$ARTIFACTS_OUT/.restore-staging.XXXXXX")"
  echo "unpacking the artifact archive ..."
  tar -xzf "$ARCHIVE" -C "$STAGE" & CHILD=$!
  wait "$CHILD" || die "cannot unpack the artifact archive"
  CHILD=""
fi

echo "restoring the database ..."
if [ "$FORCE" = 1 ] && [ -f "$DIR/MANIFEST" ]; then
  sed -n '/^--- rows per table/,$s/=[0-9]*$//p' "$DIR/MANIFEST" > "$MARK/tables"
  more="$($PSQL "$TARGET" -Atc "select tablename from pg_tables where schemaname='public' order by 1" | grep -vxF -f "$MARK/tables" | tr '\n' ' ')"
  [ -z "$more" ] || echo "restore: -f also drops these tables, which the backup does not have: $more" >&2
fi
AT=database
# One transaction, so a failure leaves the target as it was. The commit is sent only after the whole dump: psql rolls back when its
# input ends without one, and "whole" is noted before the commit goes, so without the note there was none.
mkfifo "$MARK/pipe"
{ echo 'begin;'; guard "$FORCE"; dump_to --no-owner --no-privileges --file=- && close_outbox && : > "$MARK/whole" && printf 'commit;\n\\echo ppm-committed\n'; } \
  > "$MARK/pipe" & FEED=$!
to_database < "$MARK/pipe" > "$MARK/out" & CHILD=$!
wait "$CHILD" || { ENDED=$?; die "the restore of the database failed"; }
CHILD=""; FEED=""
grep -q '^ppm-committed$' "$MARK/out" || die "the restore of the database failed"

AT=files
if [ -z "$ARCHIVE" ]; then
  echo "note: the backup holds no file archive; no file was restored, and none was deleted" >&2
elif [ -n "${ARTIFACT_UNTAR_CMD:-}" ]; then
  # What was there is deleted only here: with -f, and with the database restored.
  if [ -n "${ARTIFACT_FIND_CMD:-}" ] && [ -n "$there" ]; then
    echo "deleting what the artifact store holds, with ARTIFACT_FIND_CMD ..."
    $ARTIFACT_FIND_CMD -delete < /dev/null & CHILD=$!
    wait "$CHILD" || die "ARTIFACT_FIND_CMD -delete failed"
    CHILD=""
    there="$($ARTIFACT_FIND_CMD < /dev/null)" || die "ARTIFACT_FIND_CMD failed"
    [ -z "$there" ] || { printf '%s\n' "$there" | sed -n '1,5s/^/  /p' >&2; die "ARTIFACT_FIND_CMD -delete left files in the store, such as those above"; }
  fi
  echo "restoring the artifact store with ARTIFACT_UNTAR_CMD ..."
  sh -c "$ARTIFACT_UNTAR_CMD" < "$ARCHIVE" & CHILD=$!
  wait "$CHILD" || die "ARTIFACT_UNTAR_CMD failed"
  CHILD=""
elif [ -n "$STAGE" ]; then
  echo "restoring the artifact store into $ARTIFACTS_OUT ..."
  # The trailing slash follows a destination that is a symbolic link.
  others() { find "$ARTIFACTS_OUT/" -mindepth 1 -maxdepth 1 ! -name "$(basename "$STAGE")" "$@"; }
  others -exec rm -rf {} + || die "cannot delete the old files"
  there="$(others)" || die "cannot look into $ARTIFACTS_OUT"
  [ -z "$there" ] || die "old files are left in $ARTIFACTS_OUT"
  find "$STAGE" -mindepth 1 -maxdepth 1 -exec sh -c 'mv "$@" "$0"/' "$ARTIFACTS_OUT" {} +
  # The archive's "./" entry (the store's own mode and owner) landed on the staging directory: pass it on.
  if tar -tzf "$ARCHIVE" | grep -qx './'; then
    tar -cf - -C "$STAGE" --no-recursion . | tar -xf - -C "$ARTIFACTS_OUT/"
  fi
  rmdir "$STAGE"
  STAGE=""
else
  echo "note: the backup holds an artifact archive; pass -a ARTIFACT_DIR to restore it" >&2
fi
echo "restore complete"
