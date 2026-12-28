#!/bin/sh
# AU-220. Exercise the stop command and exit trap without touching a Compose stack.
set -eu
cd "$(dirname "$0")/.."
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
export PATH="$tmp:$PATH" LOG="$tmp/calls"
unset POSTGRES_PASSWORD

cat > "$tmp/podman" <<'PODMAN'
#!/bin/sh
set -eu
echo "$*" >> "$LOG"
test -n "${POSTGRES_PASSWORD:-}"
case "$*" in
  "compose --profile demo up "*) exit "${START_STATUS:-0}" ;;
  "compose --profile demo exec "*)
    if [ "${CHECK_STATUS:-0}" != 0 ]; then exit "$CHECK_STATUS"; fi
    case "$*" in */api/plans) echo 401 ;; *) echo 200 ;; esac
    ;;
  "compose --profile demo rm "*) exit "${STOP_STATUS:-0}" ;;
  *) exit 24 ;;
esac
PODMAN
cat > "$tmp/curl" <<'CURL'
#!/bin/sh
case "$*" in
  *--head*) echo 'Content-Type: text/html' ;;
  *) echo 200 ;;
esac
CURL
chmod +x "$tmp/podman" "$tmp/curl"

# Check the exact service set, including one-shot jobs. Never allow down or volume removal.
awk '/^  [a-z-]+:$/ {service = $1; sub(/:$/, "", service)}
     /^    profiles: \["demo"\]/ {print service}' compose.yaml | sort > "$tmp/expected"
test "$(wc -l < "$tmp/expected")" -eq 6
check_stop() {
  test "$(wc -l < "$LOG")" -eq "$1"
  tail -1 "$LOG" | sed -n 's/^compose --profile demo rm -sf //p' | tr ' ' '\n' | sort > "$tmp/actual"
  diff -u "$tmp/expected" "$tmp/actual"
}

bin/test-demo stop
check_stop 1
: > "$LOG"
status=0
START_STATUS=22 bin/test-demo full || status=$?
test "$status" -eq 22
check_stop 2
: > "$LOG"
status=0
CHECK_STATUS=23 bin/test-demo full || status=$?
test "$status" -eq 23
check_stop 3
: > "$LOG"
status=0
STOP_STATUS=25 bin/test-demo stop || status=$?
test "$status" -eq 25
check_stop 1

: > "$LOG"
bin/test-demo full
check_stop 7

# Every translation of the tutorial must use the scoped helper and keep data.
python3 - <<'CHECK'
from pathlib import Path

tutorial = Path("locales/en-001/topics/tutorial/.locale-peer-id").read_text()
for marker in Path("locales").rglob(".locale-peer-id"):
    if marker.read_text() == tutorial:
        page = marker.with_name("index.md")
        text = page.read_text()
        if "bin/test-demo stop" not in text or "--profile demo down" in text or "podman volume rm" in text:
            raise SystemExit(f"{page} must use bin/test-demo stop and retain data")
CHECK
