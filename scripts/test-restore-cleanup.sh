#!/bin/sh
# Exercise the restore drill's database ownership on failure, without touching a database.
set -eu
HERE="$(cd "$(dirname "$0")" && pwd)"
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
export CALLS="$work/calls"
export DB_URL=postgres:///fixture PG_RESTORE="$work/pg_restore" PSQL="$work/psql"
unset ARTIFACT_DIR PROJECT_PORTFOLIO_MANAGEMENT_ARTIFACT_DIR ARTIFACT_TAR_CMD
unset BACKUP_PASSPHRASE_FILE BACKUP_GPG_RECIPIENT

cat > "$PSQL" <<'SH'
#!/bin/sh
case "$3" in
  'create database '*) echo create >> "$CALLS"; [ "$SCENARIO" != collision ] ;;
  'drop database '*) echo drop >> "$CALLS" ;;
  -q) cat > /dev/null ;;   # restore.sh's look at the database
esac
SH
cat > "$PG_RESTORE" <<'SH'
#!/bin/sh
case "$*" in *--list*) exit 0 ;; esac
echo restore >> "$CALLS"
exit 1
SH
chmod +x "$PSQL" "$PG_RESTORE"

check_failure() {
  SCENARIO=$1; export SCENARIO
  expected_calls=$2
  shift 2
  : > "$CALLS"
  if "$HERE/restore-test.sh" "$@" > "$work/log" 2>&1; then
    echo "expected the $SCENARIO drill to fail" >&2; exit 1
  fi
  if [ "$(paste -sd ',' "$CALLS")" != "$expected_calls" ]; then
    echo "unexpected database commands during $SCENARIO:" >&2; cat "$CALLS" >&2; exit 1
  fi
  if [ "$SCENARIO" = retained ]; then
    grep -q '^kept scratch database:' "$work/log"
  elif grep -q '^kept scratch database:' "$work/log"; then
    echo "reported a retained database during $SCENARIO" >&2; exit 1
  fi
}

export PG_DUMP=false
check_failure backup ''
check_failure backup '' -k
export PG_DUMP=true
check_failure collision create
check_failure collision create -k
check_failure restore create,restore,drop
check_failure retained create,restore -k
echo "RESTORE CLEANUP TEST PASSED"
