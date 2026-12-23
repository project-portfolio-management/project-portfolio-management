#!/bin/sh
# restore.sh must refuse before it touches the database when the artifacts cannot be restored (AU-20).
# Command doubles: no database.
set -eu
HERE="$(cd "$(dirname "$0")" && pwd)"
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
export CALLS="$work/calls" PG_RESTORE="$work/pg_restore" PSQL="$work/psql"
unset ARTIFACT_UNTAR_CMD ARTIFACT_FIND_CMD RESTORE_FROM_STDIN BACKUP_PASSPHRASE_FILE

cat > "$PSQL" <<'SH'
#!/bin/sh
case "$*" in *' -o '*) cat > /dev/null ;; *) echo "${TABLES:-0}" ;; esac
SH
cat > "$PG_RESTORE" <<'SH'
#!/bin/sh
echo restore >> "$CALLS"
exit "${RESTORE_EXIT:-0}"
SH
chmod +x "$PSQL" "$PG_RESTORE"

sums() { if command -v sha256sum >/dev/null 2>&1; then sha256sum "$@"; else shasum -a 256 "$@"; fi; }
mkdir -p "$work/source/ab" "$work/good" "$work/corrupt"
echo new > "$work/source/ab/file"
echo hidden > "$work/source/.hidden"
echo dump > "$work/good/db.dump"
cp "$work/good/db.dump" "$work/corrupt/db.dump"
umask 022
chmod 750 "$work/source"
tar -czf "$work/good/artifacts.tar.gz" -C "$work/source" .
echo "not an archive" > "$work/corrupt/artifacts.tar.gz"
for b in good corrupt; do ( cd "$work/$b" && sums db.dump artifacts.tar.gz > SHA256SUMS ); done

fail() { echo "FAILED ($case_name): $1" >&2; cat "$work/log" >&2; exit 1; }
# restore <expected exit: ok|refused> <expected pg_restore calls> <backup> [restore.sh options]
restore() {
  want=$1; calls=$2; backup=$3; shift 3
  : > "$CALLS"
  if "$HERE/restore.sh" "$work/$backup" postgres:///fixture "$@" > "$work/log" 2>&1; then got=ok; else got=refused; fi
  [ "$got" = "$want" ] || fail "expected $want, got $got"
  [ "$(grep -c . "$CALLS" || true)" = "$calls" ] || fail "expected $calls pg_restore calls"
}
occupied() { rm -rf "$work/out"; mkdir -p "$work/out"; echo old > "$work/out/keep"; }
untouched() { [ "$(ls -A "$work/out")" = keep ] && [ "$(cat "$work/out/keep")" = old ] || fail "the destination changed"; }

case_name="artifact directory not empty, no -f"; occupied
restore refused 0 good -a "$work/out"; untouched
case_name="artifact destination is a file"; rm -rf "$work/out"; echo x > "$work/out"
restore refused 0 good -a "$work/out"
restore refused 0 good -a "$work/out" -f
case_name="database has tables, no -f"; rm -rf "$work/out"
export TABLES=3
restore refused 0 good -a "$work/out"
unset TABLES
case_name="unreadable archive"; occupied
restore refused 0 corrupt -a "$work/out" -f; untouched
case_name="unreadable archive, untar command"
export ARTIFACT_UNTAR_CMD="cat > /dev/null"
restore refused 0 corrupt
unset ARTIFACT_UNTAR_CMD
case_name="the database restore fails"; occupied
export RESTORE_EXIT=1
restore refused 1 good -a "$work/out" -f; untouched
export TABLES=3
restore refused 1 good -a "$work/out" -f; untouched
unset RESTORE_EXIT
case_name="replace a database with tables, and the files"; occupied
restore ok 1 good -a "$work/out" -f
[ "$(cat "$work/out/ab/file")" = new ] || fail "files missing"
unset TABLES

check_restored() {
  [ "$(cat "$work/out/ab/file")" = new ] && [ "$(cat "$work/out/.hidden")" = hidden ] || fail "files missing"
  [ "$(ls -A "$work/out" | sort | tr '\n' ' ')" = ".hidden ab " ] || fail "left over: $(ls -A "$work/out")"
}
case_name="replace with -f"; occupied
restore ok 1 good -a "$work/out" -f; check_restored
case_name="new destination"; rm -rf "$work/out"
restore ok 1 good -a "$work/out"; check_restored
case_name="symlinked destination, not empty, no -f"; occupied; rm -rf "$work/link"; ln -s "$work/out" "$work/link"
restore refused 0 good -a "$work/link"; untouched
case_name="symlinked destination, replace with -f"; occupied; mkdir "$work/out/ab"; echo stale > "$work/out/ab/old"
restore ok 1 good -a "$work/link" -f; check_restored
[ -L "$work/link" ] || fail "the link was replaced"
[ ! -e "$work/out/ab/old" ] || fail "an old file survived"
case_name="the directory's own mode is restored"; rm -rf "$work/out"
restore ok 1 good -a "$work/out"; check_restored
# Whatever a plain unpack gives with this machine's tar (GNU tar applies the archive's "./" mode; bsdtar does not).
mkdir "$work/plain"; tar -xzf "$work/good/artifacts.tar.gz" -C "$work/plain"
[ "$(ls -ld "$work/out" | cut -c1-10)" = "$(ls -ld "$work/plain" | cut -c1-10)" ] || fail "mode: $(ls -ld "$work/out")"
case_name="untar command"
export ARTIFACT_UNTAR_CMD="cat > '$work/piped'"
piped() { cmp -s "$work/piped" "$work/good/artifacts.tar.gz" || fail "the command did not get the archive"; rm "$work/piped"; }
restore ok 1 good -f; piped
case_name="untar command, no way to look at the store, no -f"
restore refused 0 good; [ ! -e "$work/piped" ] || fail "the command ran"
case_name="untar command, store not empty, no -f"; occupied
export ARTIFACT_FIND_CMD="find $work/out -mindepth 1"
restore refused 0 good; untouched; [ ! -e "$work/piped" ] || fail "the command ran"
case_name="untar command, store not empty, the database restore fails"
export RESTORE_EXIT=1
restore refused 1 good -f; untouched
unset RESTORE_EXIT
case_name="untar command, store not empty, -f"
restore ok 1 good -f; piped
[ -z "$(ls -A "$work/out")" ] || fail "an old file survived"
case_name="untar command, empty store, no -f"
restore ok 1 good; piped
case_name="untar command, the store cannot be looked at"; rm -rf "$work/out"
restore refused 0 good -f
echo "RESTORE REFUSAL TEST PASSED"
