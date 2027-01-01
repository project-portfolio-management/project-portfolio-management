#!/usr/bin/env bash
# The ZAP passive scans (AU-279): the API from its OpenAPI document, signed in with a test token, and the web client as a
# visitor who is not signed in. Each must see a set number of its own URLs answer 200: a scan of refusals proves nothing.
#
#   PPM_SMOKE_TOKEN_FILE=$PWD/token scripts/container-smoke.sh scan-up
#   PPM_SMOKE_TOKEN_FILE=$PWD/token scripts/zap-scan.sh
#   scripts/container-smoke.sh api-down
#
# Environment: PPM_SMOKE_API_PORT, PPM_SMOKE_UI_PORT (as in container-smoke.sh), PPM_ZAP_MIN_API_OK, PPM_ZAP_MIN_UI_OK,
# PPM_ZAP_IMAGE (default: the one CI pins).
set -euo pipefail
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
# The pin lives in ci.yml, where scripts/update-image-digests.py finds it.
zap_image="${PPM_ZAP_IMAGE:-$(sed -n 's/^ *PPM_ZAP_IMAGE: *//p' "$root/.github/workflows/ci.yml")}"
[ -n "$zap_image" ] || { echo "zap-scan: no PPM_ZAP_IMAGE, and none in ci.yml" >&2; exit 1; }
api="http://127.0.0.1:${PPM_SMOKE_API_PORT:-18241}"
web="http://127.0.0.1:${PPM_SMOKE_UI_PORT:-18300}"
# Seen on 1 January 2027, on an empty database: 89 to 92, and 1630. A scan that is refused everywhere sees only the few public URLs.
min_api="${PPM_ZAP_MIN_API_OK:-70}"
min_web="${PPM_ZAP_MIN_UI_OK:-100}"
token_file="${PPM_SMOKE_TOKEN_FILE:?set PPM_SMOKE_TOKEN_FILE to the token scan-up wrote}"
[ -s "$token_file" ] || { echo "zap-scan: no token in $token_file" >&2; exit 1; }
failed=0

# scan <name> <target> <minimum> <podman run options...> -- <ZAP command...>
scan() {
  local name=$1 target=$2 minimum=$3 out status=0 got=0
  shift 3
  local options=()
  while [ "$1" != "--" ]; do options+=("$1"); shift; done
  shift
  out="$(mktemp -d "${TMPDIR:-/tmp}/ppm-zap.XXXXXX")"
  chmod 777 "$out" # ZAP runs as its own user inside the container
  podman run --rm --network=host \
    -v "$root/.zap:/zap/wrk:ro,Z" -v "$out:/zap/out:Z" -e "PPM_ZAP_TARGET=$target" ${options[@]+"${options[@]}"} \
    "$zap_image" "$@" -c rules.tsv -a --hook=/zap/wrk/count_ok.py || status=$?
  if [ -f "$out/ok-urls" ]; then got="$(grep -c . "$out/ok-urls" || true)"; fi
  if [ -s "$out/cacheable" ]; then
    sed 's/^/::error::an API response is marked cacheable: /' "$out/cacheable"
    failed=1
  fi
  rm -rf "$out"
  echo "zap-scan: $name: $got URLs answered 200 (at least $minimum wanted), scanner exit $status"
  if [ "$status" -ne 0 ]; then echo "::error::ZAP $name scan reported findings or failed (exit $status)"; failed=1; fi
  if [ "$got" -lt "$minimum" ]; then echo "::error::$name: $got URLs answered 200, fewer than $minimum"; failed=1; fi
}

# The token is passed by name, so that it is in no command line.
ZAP_AUTH_HEADER_VALUE="Bearer $(cat "$token_file")"
export ZAP_AUTH_HEADER_VALUE
scan API "$api" "$min_api" -e ZAP_AUTH_HEADER_VALUE -e ZAP_AUTH_HEADER_SITE=127.0.0.1 -- \
  zap-api-scan.py -t "$api/api-docs/openapi.json" -f openapi -S
unset ZAP_AUTH_HEADER_VALUE
scan web "$web" "$min_web" -- zap-baseline.py -t "$web"
exit "$failed"
