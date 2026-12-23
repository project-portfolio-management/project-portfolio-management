#!/bin/sh
# Restore a backup made by scripts/backup.sh into a database (and artifact directory).
#
#   scripts/restore.sh BACKUP_DIR TARGET_DB_URL [-a ARTIFACT_DIR] [-f]
#
# Verifies SHA256SUMS first and refuses to continue on any mismatch. Both destinations are checked, and the
# artifact archive is unpacked into a staging directory inside ARTIFACT_DIR, before the database is touched; the
# files replace what is there only after the database has been restored. Refuses to
# restore into a database that already has tables unless -f is given. -f REPLACES the
# database's `public` schema: every table, view, sequence, function and type in it is dropped, those the backup
# does not have included (a newer release's tables, which may refer to the ones replaced, or a table of your own; the
# tables are named first), and the backup restored, all in one transaction. What belongs to an extension stays. Nothing outside
# `public` is dropped: where a view, a foreign key, a function, a trigger, a column or a publication elsewhere depends on something
# that would go, the script names it and refuses. The target
# database must exist (createdb), and the restoring role needs to create tables and to own what -f drops.
#
# Environment: PG_RESTORE, PSQL override the commands (see scripts/backup.sh).
# ARTIFACT_UNTAR_CMD reads the gzip tar on stdin and unpacks it where the service
# expects it (compose: "podman compose run --rm --no-deps -T api tar -C /app/data/artifacts -xz");
# it replaces -a, and must delete nothing. ARTIFACT_FIND_CMD is the `find` command that lists what is there
# (compose: "podman compose run --rm --no-deps -T api find /app/data/artifacts -mindepth 1"). Without -f a store that holds
# anything is refused, and so is one that cannot be looked at. With -f the same command runs again with -delete, once the
# database is restored; with -f and no ARTIFACT_FIND_CMD the old files stay beside the restored ones.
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

PLAIN=""; STAGE=""; MARK=""
cleanup() {
  status=$?
  trap - EXIT HUP INT TERM
  [ -z "$PLAIN" ] || rm -rf "$PLAIN"
  [ -z "$MARK" ] || rm -rf "$MARK"
  [ -z "$STAGE" ] || rm -rf "$STAGE"
  exit "$status"
}
trap cleanup EXIT
trap 'exit 1' HUP INT TERM

sha256check() { if command -v sha256sum >/dev/null 2>&1; then sha256sum -c "$@"; else shasum -a 256 -c "$@"; fi; }

[ -f "$DIR/SHA256SUMS" ] || { echo "restore: $DIR has no SHA256SUMS; not a backup" >&2; exit 1; }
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

existing="$($PSQL "$TARGET" -Atc "select count(*) from pg_tables where schemaname='public'")"
if [ "$existing" != "0" ] && [ "$FORCE" != 1 ]; then
  echo "restore: target database already has $existing tables; use -f to replace them" >&2
  exit 1
fi

# Everything in `public` that is not an extension's. pg_restore --clean drops only what the backup has, so it stops at a newer
# release's table that refers to an older one, and leaves the others behind for the next migration to trip over (AU-185).
# The statements are all written before the first one runs; a table takes its own sequences and row type with it.
#
# `cascade` also reaches outside `public`. So what is outside, and depends on anything at all, is noted before the drops; if any of it is
# gone after them, the statement fails and names it, and the transaction undoes the drops. What only went along with another thing
# on the list (a view's rule, a constraint's triggers) is left out of it. A table's trigger, rule, default or policy has no schema of
# its own: it is where its table is.
clear_public() {
  cat <<'SQL'
set local client_min_messages = warning;
do $do$ declare statements text[]; s text; noted jsonb; lost text; begin
  select jsonb_agg(jsonb_build_object('class', d.classid::bigint, 'id', d.objid::bigint, 'part', d.objsubid, 'name', i.type || ' ' || i.identity, 'with', d.parents))
    into noted from (
      select classid, objid, objsubid, jsonb_agg(jsonb_build_array(refclassid::bigint, refobjid::bigint, refobjsubid)) filter (where deptype <> 'n') as parents
        from pg_depend where classid <> 0 group by classid, objid, objsubid
    ) d cross join lateral pg_identify_object(d.classid, d.objid, d.objsubid) i
    where case when i.schema is not null then i.schema not in ('public', 'pg_toast')
      when d.classid in ('pg_trigger'::regclass, 'pg_rewrite'::regclass, 'pg_attrdef'::regclass, 'pg_policy'::regclass) then exists (
        select from pg_class c where c.relnamespace not in ('public'::regnamespace, 'pg_toast'::regnamespace) and c.oid = coalesce(
          (select tgrelid from pg_trigger where d.classid = 'pg_trigger'::regclass and oid = d.objid),
          (select ev_class from pg_rewrite where d.classid = 'pg_rewrite'::regclass and oid = d.objid),
          (select adrelid from pg_attrdef where d.classid = 'pg_attrdef'::regclass and oid = d.objid),
          (select polrelid from pg_policy where d.classid = 'pg_policy'::regclass and oid = d.objid)))
      else d.classid in ('pg_publication_rel'::regclass, 'pg_event_trigger'::regclass, 'pg_extension'::regclass) end;
  select array_agg(statement order by place) into statements from (
    select case when c.relkind in ('r', 'p') then 1 else 2 end as place, format('drop %s if exists public.%I cascade',
        case c.relkind when 'v' then 'view' when 'm' then 'materialized view' when 'f' then 'foreign table'
          when 'S' then 'sequence' else 'table' end, c.relname) as statement
      from pg_class c where c.relnamespace = 'public'::regnamespace and c.relkind in ('r', 'p', 'v', 'm', 'f', 'S')
        and not exists (select from pg_depend d where d.classid = 'pg_class'::regclass and d.objid = c.oid and d.deptype = 'e')
    union all
    select 3, format('drop routine if exists public.%I(%s) cascade', p.proname, pg_get_function_identity_arguments(p.oid))
      from pg_proc p where p.pronamespace = 'public'::regnamespace
        and not exists (select from pg_depend d where d.classid = 'pg_proc'::regclass and d.objid = p.oid and d.deptype = 'e')
    union all
    select 4, format('drop type if exists public.%I cascade', t.typname)
      from pg_type t left join pg_class c on c.oid = t.typrelid where t.typnamespace = 'public'::regnamespace
        and (t.typtype in ('d', 'e', 'r') or (t.typtype = 'c' and c.relkind = 'c'))
        and not exists (select from pg_depend d where d.classid = 'pg_type'::regclass and d.objid = t.oid and d.deptype = 'e')
  ) as everything;
  foreach s in array coalesce(statements, '{}') loop execute s; end loop;
  with gone as (
    select n.* from jsonb_to_recordset(noted) as n(class bigint, id bigint, part int, name text, "with" jsonb)
      where not exists (select from pg_depend d where d.classid::bigint = n.class and d.objid::bigint = n.id and d.objsubid = n.part)
  ) select coalesce(string_agg(distinct '  ' || g.name, E'\n') filter (where not exists (select from jsonb_array_elements(g."with") p join gone o
      on o.class = (p->>0)::bigint and o.id = (p->>1)::bigint and o.part in (0, (p->>2)::int))),
    string_agg(distinct '  ' || g.name, E'\n')) into lost from gone g;
  if lost is not null then raise exception E'ppm-outside-public\n%', lost; end if;
end $do$;
SQL
}

# Rehearse the drops and undo them, so that a refusal comes before anything else is done.
if [ "$existing" != 0 ]; then
  MARK="$(mktemp -d)"
  { echo 'begin;'; clear_public; echo 'rollback;'; } |
    $PSQL "$TARGET" -X -q -v ON_ERROR_STOP=1 -v VERBOSITY=terse -o /dev/null 2> "$MARK/why" || {
      if grep -q 'ppm-outside-public' "$MARK/why"; then
        echo "restore: refusing: -f would also drop these, which are outside the public schema and depend on something in it:" >&2
        sed '/ppm-outside-public/d' "$MARK/why" >&2
        echo "restore: drop them yourself, and make them again after the restore; nothing was restored" >&2
      else
        cat "$MARK/why" >&2
        echo "restore: the database cannot be cleared; nothing was restored" >&2
      fi
      exit 1
    }
fi

# The artifacts, checked before the database is touched (a restore must not stop half way).
ARCHIVE="$DIR_DATA/artifacts.tar.gz"
[ -f "$ARCHIVE" ] || ARCHIVE=""
if [ -n "$ARCHIVE" ] && [ -n "${ARTIFACT_UNTAR_CMD:-}" ]; then
  tar -tzf "$ARCHIVE" >/dev/null || { echo "restore: cannot read the artifact archive; nothing was restored" >&2; exit 1; }
  if [ -n "${ARTIFACT_FIND_CMD:-}" ]; then
    # Also with -f: a command that cannot run now would leave the files undone after the database.
    there="$($ARTIFACT_FIND_CMD < /dev/null)" || { echo "restore: ARTIFACT_FIND_CMD failed; nothing was restored" >&2; exit 1; }
    if [ -n "$there" ] && [ "$FORCE" != 1 ]; then
      echo "restore: the artifact store is not empty; use -f to replace its contents (nothing was restored)" >&2
      exit 1
    fi
  elif [ "$FORCE" != 1 ]; then
    echo "restore: ARTIFACT_UNTAR_CMD needs ARTIFACT_FIND_CMD, to see that the store is empty (or -f); nothing was restored" >&2
    exit 1
  fi
elif [ -n "$ARCHIVE" ] && [ -n "$ARTIFACTS_OUT" ]; then
  if [ -e "$ARTIFACTS_OUT" ] && [ ! -d "$ARTIFACTS_OUT" ]; then
    echo "restore: artifact destination $ARTIFACTS_OUT is not a directory; nothing was restored" >&2
    exit 1
  fi
  if [ "$FORCE" != 1 ] && [ -d "$ARTIFACTS_OUT" ] && [ -n "$(find "$ARTIFACTS_OUT/" -mindepth 1 -maxdepth 1 -print -quit)" ]; then
    echo "restore: artifact directory $ARTIFACTS_OUT is not empty; use -f to replace its contents (nothing was restored)" >&2
    exit 1
  fi
  mkdir -p "$ARTIFACTS_OUT"
  STAGE="$(mktemp -d "$ARTIFACTS_OUT/.restore-staging.XXXXXX")"
  echo "unpacking the artifact archive ..."
  tar -xzf "$ARCHIVE" -C "$STAGE" || { echo "restore: cannot unpack the artifact archive; nothing was restored" >&2; exit 1; }
fi

# pg_restore with the dump as its input, and the given options.
dump_to() {
  if [ "${RESTORE_FROM_STDIN:-0}" = 1 ]; then
    $PG_RESTORE --no-owner --no-privileges --clean --if-exists "$@" < "$DIR_DATA/db.dump"
  else
    $PG_RESTORE --no-owner --no-privileges --clean --if-exists "$@" "$DIR_DATA/db.dump"
  fi
}

echo "restoring the database ..."
# One transaction either way, so a failure leaves the target as it was.
if [ "$existing" = 0 ]; then
  dump_to --single-transaction --dbname="$TARGET"
else
  if [ -f "$DIR/MANIFEST" ]; then
    sed -n '/^--- rows per table/,$s/=[0-9]*$//p' "$DIR/MANIFEST" > "$MARK/tables"
    more="$($PSQL "$TARGET" -Atc "select tablename from pg_tables where schemaname='public' order by 1" | grep -vxF -f "$MARK/tables" | tr '\n' ' ')"
    [ -z "$more" ] || echo "restore: -f also drops these tables, which the backup does not have: $more" >&2
  fi
  # The commit is sent only after the whole dump: psql rolls back when its input ends without one.
  { echo 'begin;'; clear_public; dump_to --file=- && echo 'commit;' && : > "$MARK/whole"; } |
    $PSQL "$TARGET" -X -q -v ON_ERROR_STOP=1 -o /dev/null && [ -f "$MARK/whole" ] ||
    { echo "restore: the restore failed and was rolled back; the database is as it was, and no artifact file was restored" >&2; exit 1; }
fi
# A dump without privileges gives PUBLIC the right to run every function again. The outbox's trigger functions run with their
# owner's rights and are for their owner alone, as migration 20261219000133 leaves them. Nobody else's function is touched.
$PSQL "$TARGET" -v ON_ERROR_STOP=1 -qc 'do $do$ declare f regprocedure; begin
  for f in select p.oid::regprocedure from pg_proc p where p.proname in ($q$axa_outbox_owe$q$, $q$axa_outbox_follow$q$)
    and p.pronamespace = $q$public$q$::regnamespace and pg_get_userbyid(p.proowner) = current_user loop
    execute format($q$revoke all on function %s from public$q$, f);
  end loop; end $do$' || { echo "restore: the database is restored, but PUBLIC may still run the outbox's functions, and no artifact file was restored; mend the cause and run it again with -f" >&2; exit 1; }

if [ -n "$ARCHIVE" ]; then
  if [ -n "${ARTIFACT_UNTAR_CMD:-}" ]; then
    # What was there is deleted only here: with -f, and with the database restored.
    if [ -n "${ARTIFACT_FIND_CMD:-}" ] && [ -n "$there" ]; then
      echo "deleting what the artifact store holds, with ARTIFACT_FIND_CMD ..."
      $ARTIFACT_FIND_CMD -delete < /dev/null
    fi
    echo "restoring the artifact store with ARTIFACT_UNTAR_CMD ..."
    sh -c "$ARTIFACT_UNTAR_CMD" < "$ARCHIVE"
  elif [ -n "$STAGE" ]; then
    echo "restoring the artifact store into $ARTIFACTS_OUT ..."
    # The trailing slash follows a destination that is a symbolic link.
    find "$ARTIFACTS_OUT/" -mindepth 1 -maxdepth 1 ! -name "$(basename "$STAGE")" -exec rm -rf {} +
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
fi
echo "restore complete"
