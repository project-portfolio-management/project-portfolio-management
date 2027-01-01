#!/usr/bin/env bash
# Tests for scripts/zap-scan.sh, with a stand-in for podman. Usage: bash scripts/test-zap-scan.sh
set -euo pipefail
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
tmp="$(mktemp -d "${TMPDIR:-/tmp}/ppm-zap-scan-test.XXXXXX")"
trap 'rm -rf "$tmp"' EXIT
# The stand-in writes as many answered URLs as the case asks for into the directory mounted on /zap/out.
cat > "$tmp/podman" <<'FAKE'
#!/usr/bin/env bash
echo "$*" >> "$LOG"
script="" out=""
for a in "$@"; do
  case "$a" in
    *:/zap/out:Z) out="${a%:/zap/out:Z}" ;;
    zap-*.py) script="$a" ;;
  esac
done
case "$script" in
  zap-api-scan.py) count="$API_OK" status="$API_STATUS"; [ -z "${API_CACHEABLE:-}" ] || echo "$API_CACHEABLE" > "$out/cacheable" ;;
  *) count="$UI_OK" status="$UI_STATUS" ;;
esac
i=0
if [ "$count" != "none" ]; then
  : > "$out/ok-urls"
  while [ "$i" -lt "$count" ]; do echo "http://127.0.0.1/$i" >> "$out/ok-urls"; i=$((i + 1)); done
fi
exit "$status"
FAKE
chmod +x "$tmp/podman"
echo "v4.public.not-a-real-token" > "$tmp/token"
export LOG="$tmp/log"

expect() { # expected exit, API 200s, UI 200s, API scanner status, UI scanner status, what is tested
  local got=0
  : > "$LOG"
  PATH="$tmp:$PATH" API_OK=$2 UI_OK=$3 API_STATUS=$4 UI_STATUS=$5 PPM_SMOKE_TOKEN_FILE="$tmp/token" \
    PPM_ZAP_MIN_API_OK=100 PPM_ZAP_MIN_UI_OK=10 bash "$here/zap-scan.sh" > "$tmp/out" 2>&1 || got=$?
  [ "$got" -eq "$1" ] || { cat "$tmp/out" >&2; echo "FAIL: $6: exit $got, expected $1" >&2; exit 1; }
}

expect 0 100 10 0 0 "both scans saw enough"
grep -q "zaproxy:stable@sha256:[0-9a-f]\{64\} zap-api-scan.py" "$LOG" || { cat "$LOG" >&2; echo "FAIL: the scanner is not the image CI pins" >&2; exit 1; }
grep -q "zap-api-scan.py .*/api-docs/openapi.json -f openapi -S" "$LOG" || { echo "FAIL: the API is not scanned from its document" >&2; exit 1; }
grep -q "zap-baseline.py -t http://127.0.0.1:18300" "$LOG" || { echo "FAIL: the web client is not scanned" >&2; exit 1; }
grep -q "ZAP_AUTH_HEADER_VALUE" "$LOG" || { echo "FAIL: the token is not handed to the API scan" >&2; exit 1; }
! grep -q "not-a-real-token" "$LOG" || { echo "FAIL: the token is on the command line" >&2; exit 1; }
expect 1 99 10 0 0 "too few API URLs answered 200"
grep -q "API: 99 URLs answered 200, fewer than 100" "$tmp/out" || { echo "FAIL: the short API count is not said" >&2; exit 1; }
expect 1 100 9 0 0 "too few web URLs answered 200"
expect 1 none 10 0 0 "no count at all"
expect 1 100 10 2 0 "a finding in the API scan"
grep -q "zap-baseline.py" "$LOG" || { echo "FAIL: the web client is not scanned after an API finding" >&2; exit 1; }
expect 1 100 10 0 1 "a finding in the web scan"
API_CACHEABLE="http://127.0.0.1/api/plans public, max-age=600" expect 1 100 10 0 0 "an API response marked cacheable"
grep -q "marked cacheable.*http://127.0.0.1/api/plans" "$tmp/out" || { echo "FAIL: the cacheable response is not named" >&2; exit 1; }
if PATH="$tmp:$PATH" PPM_SMOKE_TOKEN_FILE="$tmp/absent" bash "$here/zap-scan.sh" > "$tmp/out" 2>&1; then
  echo "FAIL: scanned with no token" >&2
  exit 1
fi
# The scan hook's reading of Cache-Control.
python3 - "$here/../.zap/count_ok.py" <<'PY'
import runpy
import sys

may_be_kept = runpy.run_path(sys.argv[1])["may_be_kept"]


def head(value):
    return "HTTP/1.1 200 OK\r\ncache-control: " + value + "\r\n\r\n"


for value in ("public", "private, max-age=60", "s-maxage=600", 'Max-Age="5"', "no-cache, public"):
    assert may_be_kept(head(value)), value
for value in ("no-store", "private, no-store", "public, max-age=60, no-store"):
    assert not may_be_kept(head(value)), value
PY
echo "zap-scan: all tests passed"
