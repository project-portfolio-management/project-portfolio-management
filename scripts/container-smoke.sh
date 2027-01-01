#!/bin/sh
# Hardened rootless Podman smoke test for the PPM container stack.
# Runs every container with --read-only, --cap-drop=ALL, --security-opt=no-new-privileges,
# explicit numeric non-root UID:GID, CPU/memory/PID limits, internal backend network, loopback-only
# ports, --pull=never, and Podman secret mounts (*_FILE).
#
# Usage:
#   scripts/container-smoke.sh [--mode full|api-up|scan-up|api-down|demo-up|demo-down]
# `scan-up` is the stack scripts/zap-scan.sh scans (AU-279): the API and the web client, a key pair made for the run,
# rate limiting off, and a one-hour test token written to PPM_SMOKE_TOKEN_FILE. `api-down` removes the stack, not that file.
#
# Environment:
#   PPM_SMOKE_PREFIX   Resource name prefix (default: ppm-smoke)
#   PPM_SMOKE_API_PORT Host loopback API port (default: 18241)
#   PPM_SMOKE_UI_PORT  Host loopback UI port (default: 18300)
#   PPM_SMOKE_DEMO_API_PORT Host loopback demo API port (default: 18242)
set -eu

REPO_ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$REPO_ROOT"

MODE="full"
while [ "$#" -gt 0 ]; do
  case "$1" in
    --mode) shift; MODE="$1" ;;
    full|api-up|scan-up|api-down|demo-up|demo-down) MODE="$1" ;;
    -h|--help)
      sed -n '2,14p' "$0" | sed 's/^# \{0,1\}//'
      exit 0
      ;;
    *) echo "container-smoke: unknown argument: $1" >&2; exit 2 ;;
  esac
  shift
done

PREFIX="${PPM_SMOKE_PREFIX:-ppm-smoke}"
API_PORT="${PPM_SMOKE_API_PORT:-18241}"
UI_PORT="${PPM_SMOKE_UI_PORT:-18300}"
DEMO_API_PORT="${PPM_SMOKE_DEMO_API_PORT:-18242}"

NET_BACK="${PREFIX}-back"
NET_FRONT="${PREFIX}-front"
VOL_PG="${PREFIX}-pg"
VOL_ART="${PREFIX}-artifacts"
VOL_SEARCH="${PREFIX}-search"

C_PG="${PREFIX}-postgres"
C_REDIS="${PREFIX}-redis"
C_API="${PREFIX}-api"
C_UI="${PREFIX}-ui"

SEC_DIR=""
RATE_LIMIT=on
PSEUDONYM_SALT=""
cleanup_stack() {
  for c in "$C_UI" "$C_API" "${PREFIX}-migrate" "$C_REDIS" "$C_PG"; do
    podman rm -f "$c" >/dev/null 2>&1 || true
  done
  for s in "${PREFIX}-pg-pw" "${PREFIX}-db-url" "${PREFIX}-redis-pw" "${PREFIX}-redis-url" "${PREFIX}-cursor-key" "${PREFIX}-paseto-keys"; do
    podman secret rm "$s" >/dev/null 2>&1 || true
  done
  for v in "$VOL_PG" "$VOL_ART" "$VOL_SEARCH"; do
    podman volume rm -f "$v" >/dev/null 2>&1 || true
  done
  podman network rm -f "$NET_BACK" "$NET_FRONT" >/dev/null 2>&1 || true
  if [ -n "$SEC_DIR" ] && [ -d "$SEC_DIR" ]; then
    rm -rf "$SEC_DIR"
  fi
}

rand_hex() {
  openssl rand -hex 32
}

wait_http() {
  url="$1"
  tries="${2:-60}"
  i=0
  while [ "$i" -lt "$tries" ]; do
    if curl --silent --fail "$url" >/dev/null 2>&1; then
      return 0
    fi
    i=$((i + 1))
    sleep 1
  done
  echo "container-smoke: timed out waiting for $url" >&2
  return 1
}

wait_pg() {
  name="$1"
  db="$2"
  user="$3"
  i=0
  while [ "$i" -lt 60 ]; do
    if podman exec "$name" pg_isready -h /tmp -U "$user" -d "$db" >/dev/null 2>&1; then
      return 0
    fi
    i=$((i + 1))
    sleep 1
  done
  podman logs "$name" >&2 || true
  return 1
}

wait_redis() {
  name="$1"
  pw="$2"
  i=0
  while [ "$i" -lt 30 ]; do
    if podman exec -e "REDISCLI_AUTH=$pw" "$name" redis-cli ping 2>/dev/null | grep -q PONG; then
      return 0
    fi
    i=$((i + 1))
    sleep 1
  done
  podman logs "$name" >&2 || true
  return 1
}

start_core_stack() {
  with_ui="${1:-1}"
  cleanup_stack

  SEC_DIR="$(mktemp -d "${TMPDIR:-/tmp}/ppm-smoke-secrets.XXXXXX")"
  chmod 700 "$SEC_DIR"

  PG_PW="$(rand_hex)"
  REDIS_PW="$(rand_hex)"
  CURSOR_KEY="$(rand_hex)"
  if [ "$MODE" = "full" ] || [ "$MODE" = "scan-up" ]; then
    openssl genpkey -algorithm ED25519 -out "$SEC_DIR/smoke-ed25519-priv.pem" >/dev/null 2>&1
    PASETO_KEYS="$(python3 - "$SEC_DIR/smoke-ed25519-priv.pem" <<'PY'
import base64, hashlib, json, subprocess, sys
der = subprocess.check_output(["openssl", "pkey", "-in", sys.argv[1], "-pubout", "-outform", "DER"])
public = der[-32:]
b64 = lambda b: base64.urlsafe_b64encode(b).rstrip(b"=").decode()
print(json.dumps({"keys": [{"kty": "OKP", "crv": "Ed25519", "use": "sig",
                            "kid": b64(hashlib.sha256(public).digest()), "x": b64(public)}]}))
PY
)"
  else
    PASETO_KEYS="$(sh "$REPO_ROOT/scripts/smoke-keys.sh")"
  fi
  DEPLOYMENT_ID="smoke-check"

  umask 077
  printf '%s' "$PG_PW" > "$SEC_DIR/pg_pw"
  printf 'postgres://ppm:%s@postgres:5432/project_portfolio_management?sslmode=require' "$PG_PW" > "$SEC_DIR/db_url"
  printf '%s' "$REDIS_PW" > "$SEC_DIR/redis_pw"
  printf 'redis://:%s@redis:6379/0' "$REDIS_PW" > "$SEC_DIR/redis_url"
  printf '%s' "$CURSOR_KEY" > "$SEC_DIR/cursor_key"
  printf '%s' "$PASETO_KEYS" > "$SEC_DIR/paseto_keys"

  podman secret create "${PREFIX}-pg-pw" "$SEC_DIR/pg_pw" >/dev/null
  podman secret create "${PREFIX}-db-url" "$SEC_DIR/db_url" >/dev/null
  podman secret create "${PREFIX}-redis-pw" "$SEC_DIR/redis_pw" >/dev/null
  podman secret create "${PREFIX}-redis-url" "$SEC_DIR/redis_url" >/dev/null
  podman secret create "${PREFIX}-cursor-key" "$SEC_DIR/cursor_key" >/dev/null
  podman secret create "${PREFIX}-paseto-keys" "$SEC_DIR/paseto_keys" >/dev/null

  podman network create --internal "$NET_BACK" >/dev/null
  podman network create "$NET_FRONT" >/dev/null
  podman volume create "$VOL_PG" >/dev/null
  podman volume create "$VOL_ART" >/dev/null
  podman volume create "$VOL_SEARCH" >/dev/null

  podman run -d --pull=never --name "$C_PG" \
    --network "$NET_BACK" --network-alias postgres \
    --user 70:70 \
    --read-only --cap-drop=ALL --security-opt=no-new-privileges \
    --cpus 2 --memory 2g --pids-limit 256 \
    --tmpfs /tmp:rw,noexec,nosuid,nodev,size=64m \
    --secret "${PREFIX}-pg-pw,target=postgres_password,uid=70,gid=70,mode=0400" \
    -e POSTGRES_USER=ppm \
    -e POSTGRES_PASSWORD_FILE=/run/secrets/postgres_password \
    -e POSTGRES_DB=project_portfolio_management \
    -v "${VOL_PG}:/var/lib/postgresql" \
    -v "$REPO_ROOT/ci/postgres-init:/docker-entrypoint-initdb.d:ro,Z" \
    project-portfolio-management-postgres:local >/dev/null
  wait_pg "$C_PG" project_portfolio_management ppm

  podman run -d --pull=never --name "$C_REDIS" \
    --network "$NET_BACK" --network-alias redis \
    --user 999:999 \
    --read-only --cap-drop=ALL --security-opt=no-new-privileges \
    --cpus 1 --memory 256m --pids-limit 128 \
    --tmpfs /tmp:rw,noexec,nosuid,nodev,size=32m \
    --secret "${PREFIX}-redis-pw,target=redis_password,uid=999,gid=999,mode=0400" \
    -e REDIS_PASSWORD_FILE=/run/secrets/redis_password \
    project-portfolio-management-redis:local >/dev/null
  wait_redis "$C_REDIS" "$REDIS_PW"

  podman run --rm --pull=never --name "${PREFIX}-migrate" \
    --network "$NET_BACK" \
    --user 1000:1000 \
    --read-only --cap-drop=ALL --security-opt=no-new-privileges \
    --cpus 2 --memory 2g --pids-limit 64 \
    --tmpfs /tmp:rw,noexec,nosuid,nodev,size=64m \
    --secret "${PREFIX}-db-url,target=db_url,uid=1000,gid=1000,mode=0400" \
    --secret "${PREFIX}-redis-url,target=redis_url,uid=1000,gid=1000,mode=0400" \
    --secret "${PREFIX}-cursor-key,target=cursor_key,uid=1000,gid=1000,mode=0400" \
    --secret "${PREFIX}-paseto-keys,target=paseto_keys,uid=1000,gid=1000,mode=0400" \
    -e APP_ENV=production \
    -e "PROJECT_PORTFOLIO_MANAGEMENT_DEPLOYMENT_ID=$DEPLOYMENT_ID" \
    -e DB_URL_FILE=/run/secrets/db_url \
    -e PROJECT_PORTFOLIO_MANAGEMENT_REDIS_URL_FILE=/run/secrets/redis_url \
    -e PROJECT_PORTFOLIO_MANAGEMENT_CURSOR_KEY_FILE=/run/secrets/cursor_key \
    -e PROJECT_PORTFOLIO_MANAGEMENT_PASETO_KEYS_FILE=/run/secrets/paseto_keys \
    -e OTLP_ENDPOINT= \
    project-portfolio-management-service:local db migrate

  start_api_container

  if [ "$with_ui" = "1" ]; then
    podman run -d --pull=never --name "$C_UI" \
      --health-cmd "$(documented_health_cmd /usr/local/bin/node)" --health-interval disable \
      --network "$NET_FRONT" --network-alias ui \
      --user 1000:1000 \
      --read-only --cap-drop=ALL --security-opt=no-new-privileges \
      --cpus 1 --memory 512m --pids-limit 128 \
      --tmpfs /tmp:rw,noexec,nosuid,nodev,size=32m \
      -e PROJECT_PORTFOLIO_MANAGEMENT_API_URL=http://api:1241 \
      -e AUTH_API_URL=http://api:1241 \
      -e "PPM_DEPLOYMENT_ID=$DEPLOYMENT_ID" \
      -p "127.0.0.1:${UI_PORT}:3000" \
      project-portfolio-management-ui:local >/dev/null
    wait_http "http://127.0.0.1:${UI_PORT}/" 40
  fi
}

# A token signed with the key made for this run, good for $1 seconds.
mint_smoke_token() {
  python3 - "$SEC_DIR/smoke-ed25519-priv.pem" "$SEC_DIR" "$1" <<'PY'
import base64, hashlib, json, os, struct, subprocess, sys, time
priv, sec_dir, lifetime = sys.argv[1], sys.argv[2], int(sys.argv[3])
der = subprocess.check_output(["openssl", "pkey", "-in", priv, "-pubout", "-outform", "DER"])
pub = der[-32:]
b64 = lambda b: base64.urlsafe_b64encode(b).rstrip(b"=").decode()
kid = b64(hashlib.sha256(pub).digest())
now = int(time.time())
payload = json.dumps({
    "sub": "00000000-0000-4000-8000-000000000091",
    "email": "smoke@example.test",
    "name": "Smoke Check",
    "iss": "authentication-service",
    "aud": "main-x-service",
    "iat": now,
    "exp": now + lifetime,
    "sid": "smoke-session",
    "attrs": {"access": ["write", "admin"]},
}, separators=(",", ":")).encode()
footer = json.dumps({"kid": kid}, separators=(",", ":")).encode()
header = b"v4.public."
pieces = [header, payload, footer, b""]
pae = struct.pack("<Q", len(pieces)) + b"".join(struct.pack("<Q", len(p)) + p for p in pieces)
pae_path = os.path.join(sec_dir, "smoke-pae.bin")
sig_path = os.path.join(sec_dir, "smoke-sig.bin")
with open(pae_path, "wb") as fh:
    fh.write(pae)
subprocess.check_call(["openssl", "pkeyutl", "-sign", "-rawin", "-inkey", priv, "-in", pae_path, "-out", sig_path])
with open(sig_path, "rb") as fh:
    sig = fh.read()
os.unlink(pae_path)
os.unlink(sig_path)
print(f"v4.public.{b64(payload + sig)}.{b64(footer)}")
PY
}

# The `--health-cmd` that operations/deployment.md gives for the probe naming $1: the images carry no health check
# (OCI, AU-281), so the smoke runs them with the documented one, which proves it works on the built image.
documented_health_cmd() {
  grep -o -- "--health-cmd '[^']*$1[^']*'" "$REPO_ROOT/operations/deployment.md" | head -1 | cut -d"'" -f2
}

start_api_container() {
  podman run -d --pull=never --name "$C_API" \
    --health-cmd "$(documented_health_cmd /app/project-portfolio-management)" --health-interval disable \
    --network "$NET_BACK" --network-alias api \
    --user 1000:1000 \
    --read-only --cap-drop=ALL --security-opt=no-new-privileges \
    --cpus 2 --memory 2g --pids-limit 256 \
    --tmpfs /tmp:rw,noexec,nosuid,nodev,size=64m \
    --secret "${PREFIX}-db-url,target=db_url,uid=1000,gid=1000,mode=0400" \
    --secret "${PREFIX}-redis-url,target=redis_url,uid=1000,gid=1000,mode=0400" \
    --secret "${PREFIX}-cursor-key,target=cursor_key,uid=1000,gid=1000,mode=0400" \
    --secret "${PREFIX}-paseto-keys,target=paseto_keys,uid=1000,gid=1000,mode=0400" \
    -e APP_ENV=production \
    -e "PROJECT_PORTFOLIO_MANAGEMENT_DEPLOYMENT_ID=$DEPLOYMENT_ID" \
    -e PORT=1241 \
    -e DB_URL_FILE=/run/secrets/db_url \
    -e DB_STATEMENT_TIMEOUT_MS=30000 \
    -e PROJECT_PORTFOLIO_MANAGEMENT_REDIS_URL_FILE=/run/secrets/redis_url \
    -e PROJECT_PORTFOLIO_MANAGEMENT_CURSOR_KEY_FILE=/run/secrets/cursor_key \
    -e PROJECT_PORTFOLIO_MANAGEMENT_PASETO_KEYS_FILE=/run/secrets/paseto_keys \
    -e PROJECT_PORTFOLIO_MANAGEMENT_REQUIRE_AUTH=true \
    -e "PROJECT_PORTFOLIO_MANAGEMENT_RATE_LIMIT=$RATE_LIMIT" \
    -e "PROJECT_PORTFOLIO_MANAGEMENT_PSEUDONYM_SALT=$PSEUDONYM_SALT" \
    -e PROJECT_PORTFOLIO_MANAGEMENT_ARTIFACT_DIR=/app/data/artifacts \
    -e PROJECT_PORTFOLIO_MANAGEMENT_SEARCH_INDEX_PATH=/app/data/search-index \
    -e OTLP_ENDPOINT= \
    -v "${VOL_ART}:/app/data/artifacts" \
    -v "${VOL_SEARCH}:/app/data/search-index" \
    -p "127.0.0.1:${API_PORT}:1241" \
    project-portfolio-management-service:local >/dev/null
  podman network connect --alias api "$NET_FRONT" "$C_API"
  wait_http "http://127.0.0.1:${API_PORT}/_health/ready" 60
}

start_scan_stack() {
  : "${PPM_SMOKE_TOKEN_FILE:?set PPM_SMOKE_TOKEN_FILE, the file to write the test token to}"
  # A scan is many requests from one address; the limiter would answer most of them 429.
  RATE_LIMIT=off
  # Without one, erasure and pseudonymisation answer 503, which the scan reports as a server error.
  PSEUDONYM_SALT="$(rand_hex)"
  start_core_stack 1
  (umask 077 && mint_smoke_token 3600 > "$PPM_SMOKE_TOKEN_FILE")
}

verify_hardening_and_secrets() {
  for c in "$C_PG" "$C_REDIS" "$C_API" "$C_UI"; do
    podman container exists "$c" || continue
    ro="$(podman inspect --format '{{.HostConfig.ReadonlyRootfs}}' "$c")"
    test "$ro" = "true" || { echo "FAIL: $c is not read-only" >&2; exit 1; }
    pids="$(podman inspect --format '{{.HostConfig.PidsLimit}}' "$c")"
    test "$pids" -gt 0 || { echo "FAIL: $c lacks pids_limit" >&2; exit 1; }
    user="$(podman inspect --format '{{.Config.User}}' "$c")"
    case "$user" in
      0|*":0"|"0:"*|"root"|"") echo "FAIL: $c runs as root or unspecified user ($user)" >&2; exit 1 ;;
    esac
    caps="$(podman inspect --format '{{json .HostConfig.CapDrop}}' "$c")"
    eff="$(podman inspect --format '{{json .EffectiveCaps}}' "$c")"
    case "$eff" in
      "null"|"[]"|"") ;;
      *) echo "FAIL: $c retains effective capabilities ($eff)" >&2; exit 1 ;;
    esac
    if ! echo "$caps" | grep -qiE '"ALL"|"CAP_ALL"|CAP_SYS_CHROOT'; then
      echo "FAIL: $c did not drop ALL capabilities ($caps)" >&2
      exit 1
    fi
    secopt="$(podman inspect --format '{{json .HostConfig.SecurityOpt}}' "$c")"
    echo "$secopt" | grep -q 'no-new-privileges' || { echo "FAIL: $c lacks no-new-privileges ($secopt)" >&2; exit 1; }
    if podman inspect --format '{{json .Config.Env}} {{json .Config.Cmd}}' "$c" | grep -qF -e "$PG_PW" -e "$REDIS_PW" -e "$CURSOR_KEY"; then
      echo "FAIL: secret leaked into Config.Env or Config.Cmd of $c" >&2
      exit 1
    fi
  done
  echo "OK: read-only rootfs, cap-drop ALL, no-new-privileges, numeric non-root user, pids_limit, and zero secrets in Config.Env/Cmd"
}

run_full_smoke() {
  trap cleanup_stack EXIT
  start_core_stack 1
  verify_hardening_and_secrets

  # Built-in executable-form health check (no curl/shell in scratch image).
  podman exec "$C_API" /app/project-portfolio-management health --ready
  podman healthcheck run "$C_API"
  podman healthcheck run "$C_UI"

  # Health probes & login enforcement.
  for probe in live ready startup; do
    curl --fail --silent --show-error "http://127.0.0.1:${API_PORT}/_health/${probe}" >/dev/null
  done
  old_code="$(curl -s -o /dev/null -w '%{http_code}' "http://127.0.0.1:${API_PORT}/_readiness")"
  test "$old_code" != "200" || { echo "FAIL: old /_readiness returned 200" >&2; exit 1; }
  anon_code="$(curl -s -o /dev/null -w '%{http_code}' "http://127.0.0.1:${API_PORT}/api/plans")"
  test "$anon_code" = "401" || { echo "FAIL: anonymous GET /api/plans returned $anon_code, expected 401" >&2; exit 1; }

  # UI security headers & anonymous proxy refusal (also proves DNS api -> API over frontend network).
  curl --silent --head "http://127.0.0.1:${UI_PORT}/en-001/signin" | grep -iq '^content-security-policy:.*frame-ancestors'
  # The built assets are served by the file handler, not by SvelteKit's hooks: they carry nosniff too (AU-279).
  asset="$(curl --silent "http://127.0.0.1:${UI_PORT}/en-001/signin" | grep -o '_app/immutable/[^"]*\.js' | head -1)"
  test -n "$asset" || { echo "FAIL: the sign-in page names no built script" >&2; exit 1; }
  curl --silent --head "http://127.0.0.1:${UI_PORT}/$asset" | grep -iq '^x-content-type-options: nosniff' ||
    { echo "FAIL: the built asset $asset has no nosniff" >&2; exit 1; }
  proxy_code="$(curl -s -o /dev/null -w '%{http_code}' "http://127.0.0.1:${UI_PORT}/api/proxy/api/plans")"
  test "$proxy_code" = "401" || { echo "FAIL: anonymous UI proxy returned $proxy_code, expected 401" >&2; exit 1; }

  # Database TLS & post-quantum hybrid key exchange check.
  used="$(podman exec "$C_PG" psql -h /tmp -U ppm -d project_portfolio_management -Atc \
    "SELECT count(*) FILTER (WHERE ssl), count(*) FILTER (WHERE NOT ssl) FROM pg_stat_ssl JOIN pg_stat_activity USING (pid) WHERE client_addr IS NOT NULL")"
  echo "TLS connections|plaintext: $used"
  test "${used%%|*}" -gt 0
  test "${used##*|}" = "0"
  podman exec -i "$C_PG" sh -s -- localhost:5432 postgres < "$REPO_ROOT/scripts/check-tls-group.sh"

  # Redis rejects unauthenticated ping.
  if podman exec "$C_REDIS" redis-cli ping 2>/dev/null | grep -q PONG; then
    echo "FAIL: Redis accepted unauthenticated ping" >&2
    exit 1
  fi

  # Background queue worker runs by default (AU-212): submit a 1-row import and wait for completion.
  smoke_token="$(mint_smoke_token 300)"
  import_resp="$(curl -sS -w '\n%{http_code}' -X POST \
    -H "Authorization: Bearer ${smoke_token}" \
    -H "Accepts-version: 1.0" \
    -H "Content-Type: application/x-ndjson" \
    --data-binary '{"kind":"Project","name":"Smoke Import Plan"}' \
    "http://127.0.0.1:${API_PORT}/api/plans/import?format=jsonl&on_keyless=create")"
  import_code="$(printf '%s\n' "$import_resp" | tail -n 1)"
  import_body="$(printf '%s\n' "$import_resp" | sed '$d')"
  if [ "$import_code" != "200" ] && [ "$import_code" != "202" ]; then
    echo "FAIL: smoke import returned HTTP $import_code: $import_body" >&2
    podman logs --tail 20 "$C_API" >&2 || true
    exit 1
  fi
  job_id="$(printf '%s' "$import_body" | python3 -c 'import json,sys; d=json.load(sys.stdin); print(d.get("job_id") or d.get("id") or "")')"
  test -n "$job_id" || { echo "FAIL: import did not return job id ($import_resp)" >&2; exit 1; }
  job_status=""
  i=0
  while [ "$i" -lt 30 ]; do
    job_json="$(curl --fail --silent --show-error \
      -H "Authorization: Bearer ${smoke_token}" \
      -H "Accepts-version: 1.0" \
      "http://127.0.0.1:${API_PORT}/api/plans/import/${job_id}")"
    job_status="$(printf '%s' "$job_json" | python3 -c 'import json,sys; print(json.load(sys.stdin).get("status", ""))')"
    case "$job_status" in
      completed) break ;;
      failed|cancelled) echo "FAIL: smoke import ended as $job_status ($job_json)" >&2; exit 1 ;;
    esac
    i=$((i + 1))
    sleep 1
  done
  test "$job_status" = "completed" || { echo "FAIL: smoke import stayed $job_status after 30s (is the worker running?)" >&2; exit 1; }
  echo "OK: bulk import job ${job_id} completed via default background worker"

  # Deployment identity refusal & rename round-trip.
  dep="$(podman exec "$C_PG" psql -h /tmp -U ppm -d project_portfolio_management -Atc 'SELECT deployment_id FROM deployment')"
  test "$dep" = "$DEPLOYMENT_ID"
  refusal="$(podman run --rm --pull=never --user 1000:1000 --read-only --cap-drop=ALL --security-opt=no-new-privileges \
    -e APP_ENV=production -e PROJECT_PORTFOLIO_MANAGEMENT_DEPLOYMENT_ID= \
    project-portfolio-management-service:local check 2>&1 || true)"
  echo "$refusal" | grep -q 'PROJECT_PORTFOLIO_MANAGEMENT_DEPLOYMENT_ID is required'

  # Persistent storage across API restart & graceful SIGTERM shutdown.
  podman run --rm --pull=never --user 1000:1000 --read-only --cap-drop=ALL --security-opt=no-new-privileges \
    -v "${VOL_ART}:/artifacts" --entrypoint /bin/sh project-portfolio-management-postgres:local \
    -c 'printf "persist-ok\n" > /artifacts/smoke-marker'
  podman stop --time 30 "$C_API" >/dev/null
  exit_code="$(podman inspect --format '{{.State.ExitCode}}' "$C_API")"
  test "$exit_code" = "0" || { echo "FAIL: graceful SIGTERM exited with $exit_code" >&2; exit 1; }
  podman rm "$C_API" >/dev/null
  start_api_container
  marker="$(podman run --rm --pull=never --user 1000:1000 --read-only --cap-drop=ALL --security-opt=no-new-privileges \
    -v "${VOL_ART}:/artifacts:ro" --entrypoint /bin/cat project-portfolio-management-postgres:local /artifacts/smoke-marker)"
  test "$marker" = "persist-ok"

  echo "PASS: all hardened Podman smoke checks succeeded"
}

start_demo_stack() {
  cleanup_stack
  podman network create --internal "$NET_BACK" >/dev/null
  podman network create "$NET_FRONT" >/dev/null
  podman volume create "$VOL_PG" >/dev/null
  podman volume create "$VOL_ART" >/dev/null
  podman volume create "$VOL_SEARCH" >/dev/null

  podman run -d --pull=never --name "$C_PG" \
    --network "$NET_BACK" --network-alias postgres-demo \
    --user 70:70 --read-only --cap-drop=ALL --security-opt=no-new-privileges \
    --cpus 2 --memory 2g --pids-limit 256 \
    --tmpfs /tmp:rw,noexec,nosuid,nodev,size=64m \
    -e POSTGRES_USER=ppm_demo -e POSTGRES_PASSWORD=demo -e POSTGRES_DB=project_portfolio_management_demo \
    -v "${VOL_PG}:/var/lib/postgresql" \
    -v "$REPO_ROOT/ci/postgres-init:/docker-entrypoint-initdb.d:ro,Z" \
    project-portfolio-management-postgres:local >/dev/null
  wait_pg "$C_PG" project_portfolio_management_demo ppm_demo

  podman run -d --pull=never --name "$C_REDIS" \
    --network "$NET_BACK" --network-alias redis-demo \
    --user 999:999 --read-only --cap-drop=ALL --security-opt=no-new-privileges \
    --cpus 1 --memory 256m --pids-limit 128 \
    --tmpfs /tmp:rw,noexec,nosuid,nodev,size=32m \
    -e REDISCLI_AUTH=demo \
    project-portfolio-management-redis:local >/dev/null
  wait_redis "$C_REDIS" demo

  podman run --rm --pull=never --name "${PREFIX}-migrate" \
    --network "$NET_BACK" \
    --user 1000:1000 --read-only --cap-drop=ALL --security-opt=no-new-privileges \
    --cpus 2 --memory 2g --pids-limit 64 \
    --tmpfs /tmp:rw,noexec,nosuid,nodev,size=64m \
    -e APP_ENV=container-dev \
    -e PROJECT_PORTFOLIO_MANAGEMENT_DEPLOYMENT_ID=demo-stack \
    -e DB_URL=postgres://ppm_demo:demo@postgres-demo:5432/project_portfolio_management_demo?sslmode=require \
    -e PROJECT_PORTFOLIO_MANAGEMENT_REDIS_URL=redis://:demo@redis-demo:6379/0 \
    -e PROJECT_PORTFOLIO_MANAGEMENT_CURSOR_KEY=demonstration-cursor-key-not-a-secret \
    -e OTLP_ENDPOINT= \
    project-portfolio-management-service:local db migrate

  podman run -d --pull=never --name "$C_API" \
    --network "$NET_BACK" --network-alias api-demo \
    --user 1000:1000 --read-only --cap-drop=ALL --security-opt=no-new-privileges \
    --cpus 2 --memory 2g --pids-limit 256 \
    --tmpfs /tmp:rw,noexec,nosuid,nodev,size=64m \
    -e APP_ENV=container-dev \
    -e PROJECT_PORTFOLIO_MANAGEMENT_DEPLOYMENT_ID=demo-stack \
    -e DB_URL=postgres://ppm_demo:demo@postgres-demo:5432/project_portfolio_management_demo?sslmode=require \
    -e PROJECT_PORTFOLIO_MANAGEMENT_REDIS_URL=redis://:demo@redis-demo:6379/0 \
    -e PROJECT_PORTFOLIO_MANAGEMENT_CURSOR_KEY=demonstration-cursor-key-not-a-secret \
    -e PROJECT_PORTFOLIO_MANAGEMENT_REQUIRE_AUTH=true \
    -e 'PROJECT_PORTFOLIO_MANAGEMENT_PASETO_KEYS={"keys":[{"kty":"OKP","crv":"Ed25519","use":"sig","kid":"sUcFiI9KaDkaCapZaN0l0Ww7unuzttFb81TY3KroWkc","x":"11l5O7wTooGagnx2rbb7qKSa7gB_SfLQmS2ZuCWtLEg"}]}' \
    -e PROJECT_PORTFOLIO_MANAGEMENT_WIP_LIMIT=2 \
    -e PROJECT_PORTFOLIO_MANAGEMENT_DEPLOYMENT_APPROVER=person:00000000-0000-4000-8000-0000000000a1 \
    -e PROJECT_PORTFOLIO_MANAGEMENT_ARTIFACT_DIR=/app/data/artifacts \
    -e PROJECT_PORTFOLIO_MANAGEMENT_SEARCH_INDEX_PATH=/app/data/search-index \
    -e OTLP_ENDPOINT= \
    -v "${VOL_ART}:/app/data/artifacts" \
    -v "${VOL_SEARCH}:/app/data/search-index" \
    -p "127.0.0.1:${DEMO_API_PORT}:1241" \
    project-portfolio-management-service:local >/dev/null
  podman network connect --alias api-demo "$NET_FRONT" "$C_API"
  wait_http "http://127.0.0.1:${DEMO_API_PORT}/_health/ready" 60

  podman run --rm --pull=never --name "${PREFIX}-seed" \
    --network "$NET_FRONT" \
    --user 1000:1000 --read-only --cap-drop=ALL --security-opt=no-new-privileges \
    --cpus 1 --memory 256m --pids-limit 64 \
    --tmpfs /tmp:rw,noexec,nosuid,nodev,size=32m \
    -e PPM_API_URL=http://api-demo:1241 \
    -v "$REPO_ROOT/scripts:/repo/scripts:ro,Z" \
    --entrypoint /usr/local/bin/node \
    project-portfolio-management-ui:local /repo/scripts/seed-demo.mjs

  podman run -d --pull=never --name "$C_UI" \
    --network "$NET_FRONT" --network-alias ui-demo \
    --user 1000:1000 --read-only --cap-drop=ALL --security-opt=no-new-privileges \
    --cpus 1 --memory 512m --pids-limit 128 \
    --tmpfs /tmp:rw,noexec,nosuid,nodev,size=32m \
    -e PPM_DEMO_MODE=true \
    -e PROJECT_PORTFOLIO_MANAGEMENT_API_URL=http://api-demo:1241 \
    -e AUTH_API_URL=http://api-demo:1241 \
    -p "127.0.0.1:${UI_PORT}:3000" \
    project-portfolio-management-ui:local >/dev/null
  wait_http "http://127.0.0.1:${UI_PORT}/" 40
}

case "$MODE" in
  full) run_full_smoke ;;
  api-up) start_core_stack 0 ;;
  scan-up) start_scan_stack ;;
  api-down) cleanup_stack ;;
  demo-up) start_demo_stack ;;
  demo-down) cleanup_stack ;;
esac
