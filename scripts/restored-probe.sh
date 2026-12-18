#!/usr/bin/env bash
# Use a restored database and artifact store through the service itself, without resetting them (TA-5).
#
#   SERVICE=path/to/project-portfolio-management DB_URL=... ARTIFACT_DIR=... scripts/restored-probe.sh seed DATABASE
#       for a test database only, before a drill: adds a plan with a file attached, so that there is an attachment to read back.
#       DATABASE is the name of the database in DB_URL, said again, as this changes it and starts the service on it
#   SERVICE=... scripts/restore-test.sh -t 'scripts/restored-probe.sh check'
#       on the restored copy (restore-test.sh exports RESTORED_DB_URL and RESTORED_ARTIFACT_DIR)
#
# "check" reads every live public plan and every file attached to one, and compares the name and the SHA-256 with the
# database's, then creates a plan, which fails if a sequence was not restored. It fails if there is nothing to read. It writes,
# so it refuses a database that is not a drill's own (ppm_restore_test_*). The service listens on 127.0.0.1 only, with sign-in
# off and nothing of the caller's environment. Needs bash, curl, jq and psql (PSQL overrides it). PORT (5198) must be free.
set -euo pipefail

mode="${1:-}"
: "${SERVICE:?set SERVICE to the program of the service}"
PSQL="${PSQL:-psql}"
PORT="${PORT:-5198}"
base="http://127.0.0.1:$PORT"
die() { echo "restored-probe: $*" >&2; exit 1; }

case "$mode" in
  seed)
    url="${DB_URL:?set DB_URL to the source database}"
    [ -n "${2:-}" ] || die "name the database to change: seed DATABASE. Never a live one"
    store="${ARTIFACT_DIR:?set ARTIFACT_DIR to the source artifact store}"
    ;;
  check)
    url="${RESTORED_DB_URL:?run by scripts/restore-test.sh -t}"
    store="${RESTORED_ARTIFACT_DIR:?run by scripts/restore-test.sh -t}"
    ;;
  *) echo "usage: $0 seed DATABASE | check" >&2; exit 2 ;;
esac

work="$(mktemp -d)"
service_pid=""
cleanup() {
  status=$?
  trap - EXIT
  if [ -n "$service_pid" ]; then kill "$service_pid" 2>/dev/null || true; wait "$service_pid" 2>/dev/null || true; fi
  if [ "$status" != 0 ] && [ -f "$work/service.log" ]; then tail -20 "$work/service.log" >&2; fi
  rm -rf "$work"
  exit "$status"
}
trap cleanup EXIT
trap 'exit 1' HUP INT TERM

sql() { $PSQL "$url" -XAtq -v ON_ERROR_STOP=1 -c "$1"; }
# psql would follow the caller's PGHOST, PGHOSTADDR, PGPORT, PGSERVICE and so on, which the service is not given, so the two could
# reach different servers: psql does without them, and the URL must say where the server is in a way both read.
for v in $(env | sed -n 's/^\(PG[A-Z]*\)=.*/\1/p'); do unset "$v"; done
host="${url#*://}"; host="${host%%[/?]*}"; host="${host##*@}"
case "$host" in ''|:*) case "$url" in *[?\&]host=?*) ;; *) die "the database URL must name its host" ;; esac ;; esac
case "$url" in *[?\&]service=*|*[?\&]hostaddr=*) die "the database URL may not use service= or hostaddr=" ;; esac
# The name is the server's answer, not read from the URL: a query parameter can name another database than the path does.
name="$(sql 'select current_database()')" || die "cannot reach the database"
if [ "$mode" = seed ]; then
  [ "$name" = "$2" ] || die "refusing: DB_URL is the database $name, not $2"
else
  case "$name" in ppm_restore_test_*) ;; *) die "refusing $name: not a restore drill's database" ;; esac
fi
sha256() { if command -v sha256sum >/dev/null 2>&1; then sha256sum "$1"; else shasum -a 256 "$1"; fi | cut -d' ' -f1; }

! curl -s -o /dev/null --max-time 2 "$base/" || die "port $PORT is in use"
# The data may be real and sign-in is off: listen on this machine only, and take nothing from the caller's environment or
# directory, so that no webhook, event relay or mail server set there hears from the copy. The people's own notification
# sinks are in the database, so the dispatcher that sends to them is turned off, and so is telemetry,
# which would go to a collector on this machine. Nothing is migrated.
service="$(cd "$(dirname "$SERVICE")" && pwd)/$(basename "$SERVICE")"
store="$(cd "$store" && pwd)"
(cd "$work" && exec env -i PATH="$PATH" HOME="$work" APP_ENV=container-dev DB_URL="$url" BINDING=127.0.0.1 PORT="$PORT" \
  DB_AUTO_MIGRATE=false PROJECT_PORTFOLIO_MANAGEMENT_SINKS_TICK_SECS=0 OTLP_ENDPOINT='' \
  PROJECT_PORTFOLIO_MANAGEMENT_REQUIRE_AUTH=false PROJECT_PORTFOLIO_MANAGEMENT_ARTIFACT_DIR="$store" \
  PROJECT_PORTFOLIO_MANAGEMENT_SEARCH_INDEX_PATH="$work/search" "$service" start) > "$work/service.log" 2>&1 &
service_pid=$!
for _ in $(seq 1 120); do
  kill -0 "$service_pid" 2>/dev/null || die "the service stopped"
  ! curl -fs -o /dev/null --max-time 2 "$base/_health/live" || break
  sleep 0.5
done
curl -fsS -o /dev/null --max-time 5 "$base/_health/live" || die "the service did not start"

create() { # the new plan's pid, from the database
  curl -fsS --max-time 20 -o "$work/created" -H 'content-type: application/json' -d "{\"name\":\"$1\"}" "$base/api/plans" \
    || die "cannot create a plan"
  sql "select pid from plans where name = '$1' order by id desc limit 1"
}

if [ "$mode" = seed ]; then
  plan="$(create "Restore drill $$")"
  [ -n "$plan" ] || die "the new plan is not in the database"
  printf '%%PDF-1.7 restore drill %s' "$plan" > "$work/file"
  curl -fsS --max-time 20 -o /dev/null -H 'content-type: application/pdf' --data-binary @"$work/file" \
    "$base/api/attachments?subject_kind=plan&subject_pid=$plan&filename=restore-drill.pdf" || die "cannot attach a file"
  echo "restored-probe: a plan and an attachment are in the source"
  exit 0
fi

live="p.deleted_at is null and not exists (select 1 from plan_access_settings s where s.plan_pid = p.pid and s.private)"
before="$(sql "select count(*) from plans")"
# In constant memory, as restore-test.sh does it.
deliveries() { sql "select count(*) || ':' || coalesce(sum(hashtextextended(d::text, 0)::numeric), 0) from $1 d"; }
sinks_before="$(deliveries sink_deliveries)"; mail_before="$(deliveries email_deliveries)"
# Lists go through a file: the exit status of a process substitution is lost, and a list cut short would pass.
sql "select p.pid from plans p where $live order by p.id" > "$work/plans" || die "cannot list the plans"
sql "select a.pid, f.sha256 from attachments a join artifacts f on f.pid = a.artifact_pid join plans p on p.pid = a.subject_pid
     where a.deleted_at is null and f.deleted_at is null and a.subject_kind = 'plan' and $live order by a.id" > "$work/files" \
  || die "cannot list the attachments"
plans=0
while read -r pid; do
  curl -fsS --max-time 20 -o "$work/plan" "$base/api/plans/$pid" < /dev/null || die "plan $pid cannot be read"
  # jq -j writes no line end of its own, so a name is compared to its last byte.
  jq -j .name "$work/plan" > "$work/name"
  [ "$(sha256 "$work/name")" = "$(sql "select encode(sha256(convert_to(name, 'UTF8')), 'hex') from plans where pid = '$pid'" < /dev/null)" ] \
    || die "plan $pid has another name than in the database"
  plans=$((plans + 1))
done < "$work/plans"
[ "$plans" -gt 0 ] || die "no plan to read: the source was empty"

files=0
while IFS='|' read -r pid digest; do
  curl -fsS --max-time 60 -o "$work/file" "$base/api/attachments/$pid/download" < /dev/null || die "attachment $pid cannot be read"
  [ "$(sha256 "$work/file")" = "$digest" ] || die "attachment $pid is not the file that was uploaded"
  files=$((files + 1))
done < "$work/files"
[ "$files" -gt 0 ] || die "no attachment to read: no plan in the source that is not private has a file"

[ -n "$(create "Restored probe $$")" ] || die "the new plan is not in the database"
[ "$(sql "select count(*) from plans")" = $((before + 1)) ] || die "the plans that were restored are no longer all there"
[ "$(deliveries sink_deliveries)" = "$sinks_before" ] && [ "$(deliveries email_deliveries)" = "$mail_before" ] \
  || die "a notification was sent, or tried, from the copy"
echo "restored-probe: $plans plans and $files attachments read through the service, and a plan created"
