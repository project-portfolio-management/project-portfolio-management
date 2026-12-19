#!/bin/sh
# Restore a backup made by scripts/backup.sh into a database (and artifact directory).
#
#   scripts/restore.sh BACKUP_DIR TARGET_DB_URL [-a ARTIFACT_DIR] [-f]
#
# Verifies SHA256SUMS first and refuses to continue on any mismatch. Both destinations are checked, and the
# artifact archive is unpacked into a staging directory inside ARTIFACT_DIR, before the database is touched; the
# files replace what is there only after the database has been restored. Refuses to
# restore into a database that already has tables unless -f is given (-f drops
# the existing objects it replaces: pg_restore --clean --if-exists). The target
# database must exist (createdb), and the restoring role needs to create tables.
#
# Environment: PG_RESTORE, PSQL override the commands (see scripts/backup.sh).
# ARTIFACT_UNTAR_CMD reads the gzip tar on stdin and unpacks it where the service
# expects it (compose: "podman compose exec -T api tar -C /app/data/artifacts -xz");
# it replaces -a. Only the archive is checked beforehand for such a command, not its destination. With the compose overrides pg_restore must read the dump from stdin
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

PLAIN=""; STAGE=""
cleanup() {
  status=$?
  trap - EXIT HUP INT TERM
  [ -z "$PLAIN" ] || rm -rf "$PLAIN"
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

# The artifacts, checked before the database is touched (a restore must not stop half way).
ARCHIVE="$DIR_DATA/artifacts.tar.gz"
[ -f "$ARCHIVE" ] || ARCHIVE=""
if [ -n "$ARCHIVE" ] && [ -n "${ARTIFACT_UNTAR_CMD:-}" ]; then
  tar -tzf "$ARCHIVE" >/dev/null || { echo "restore: cannot read the artifact archive; nothing was restored" >&2; exit 1; }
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

echo "restoring the database ..."
# Single transaction so a failure leaves the target as it was.
if [ "${RESTORE_FROM_STDIN:-0}" = 1 ]; then
  $PG_RESTORE --no-owner --no-privileges --clean --if-exists --single-transaction --dbname="$TARGET" < "$DIR_DATA/db.dump"
else
  $PG_RESTORE --no-owner --no-privileges --clean --if-exists --single-transaction --dbname="$TARGET" "$DIR_DATA/db.dump"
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
