#!/bin/sh
# Manage disposable rootless Podman CI backing services (PostgreSQL 19, Redis 8, plpgsql_check).
# Replaces GitHub Actions Docker `services:` blocks so CI runs identically locally and on any provider.
#
# Usage:
#   scripts/ci-service.sh postgres-up [db-name] [port] [password]
#   scripts/ci-service.sh postgres-down [name]
#   scripts/ci-service.sh redis-up [port] [password]
#   scripts/ci-service.sh redis-down [name]
#   scripts/ci-service.sh plcheck-up [port] [password]
#   scripts/ci-service.sh plcheck-down [name]
set -eu

REPO_ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$REPO_ROOT"

BASE_TAG="${BASE_TAG:-localhost/ppm-debian-base:local}"
cmd="${1:-}"
shift || true

ensure_base() {
  if ! podman image exists "$BASE_TAG"; then
    "$REPO_ROOT/ci/debian-base/build.sh" --tag "$BASE_TAG"
  fi
}

wait_pg() {
  name="$1"
  db="$2"
  i=0
  while [ "$i" -lt 60 ]; do
    if podman exec "$name" pg_isready -h /tmp -U postgres -d "$db" >/dev/null 2>&1; then
      return 0
    fi
    i=$((i + 1))
    sleep 1
  done
  podman logs "$name" >&2 || true
  echo "ci-service: postgres container $name failed readiness check" >&2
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
  echo "ci-service: redis container $name failed readiness check" >&2
  return 1
}

case "$cmd" in
  postgres-up)
    db="${1:-project_portfolio_management_test}"
    port="${2:-5432}"
    pw="${3:-postgres}"
    name="${CI_PG_CONTAINER:-ppm-ci-postgres}"
    ensure_base
    if ! podman image exists project-portfolio-management-postgres:local; then
      podman build --format oci --build-arg "BASE_IMAGE=$BASE_TAG" \
        -t project-portfolio-management-postgres:local \
        -f ci/postgres-tls/Containerfile .
    fi
    podman rm -f "$name" >/dev/null 2>&1 || true
    podman run -d --name "$name" \
      --user 70:70 \
      --read-only \
      --cap-drop=ALL \
      --security-opt=no-new-privileges \
      --pids-limit=256 \
      --tmpfs /var/lib/postgresql:rw,noexec,nosuid,nodev,uid=70,gid=70,size=1g \
      --tmpfs /tmp:rw,noexec,nosuid,nodev,size=64m \
      -e POSTGRES_USER=postgres \
      -e "POSTGRES_PASSWORD=$pw" \
      -e "POSTGRES_DB=$db" \
      -e POSTGRES_TLS=off \
      -p "127.0.0.1:${port}:5432" \
      -v "$REPO_ROOT/ci/postgres-init:/docker-entrypoint-initdb.d:ro,Z" \
      project-portfolio-management-postgres:local
    wait_pg "$name" "$db"
    ;;
  postgres-down)
    name="${1:-${CI_PG_CONTAINER:-ppm-ci-postgres}}"
    podman rm -f "$name" >/dev/null 2>&1 || true
    ;;
  redis-up)
    port="${1:-6379}"
    pw="${2:-redis-ci-password}"
    name="${CI_REDIS_CONTAINER:-ppm-ci-redis}"
    ensure_base
    if ! podman image exists project-portfolio-management-redis:local; then
      podman build --format oci --build-arg "BASE_IMAGE=$BASE_TAG" \
        -t project-portfolio-management-redis:local \
        -f ci/redis/Containerfile .
    fi
    podman rm -f "$name" >/dev/null 2>&1 || true
    podman run -d --name "$name" \
      --user 999:999 \
      --read-only \
      --cap-drop=ALL \
      --security-opt=no-new-privileges \
      --pids-limit=128 \
      --tmpfs /tmp:rw,noexec,nosuid,nodev,size=32m \
      -e "REDISCLI_AUTH=$pw" \
      -p "127.0.0.1:${port}:6379" \
      project-portfolio-management-redis:local
    wait_redis "$name" "$pw"
    ;;
  redis-down)
    name="${1:-${CI_REDIS_CONTAINER:-ppm-ci-redis}}"
    podman rm -f "$name" >/dev/null 2>&1 || true
    ;;
  plcheck-up)
    port="${1:-5433}"
    pw="${2:-postgres}"
    name="${CI_PLCHECK_CONTAINER:-ppm-ci-plcheck}"
    ensure_base
    podman build --format oci --build-arg "BASE_IMAGE=$BASE_TAG" \
      -t ppm-pg-plpgsql-check:local \
      -f ci/postgres-plpgsql-check/Containerfile .
    podman rm -f "$name" >/dev/null 2>&1 || true
    podman run -d --name "$name" \
      --user 70:70 \
      --read-only \
      --cap-drop=ALL \
      --security-opt=no-new-privileges \
      --pids-limit=256 \
      --tmpfs /var/lib/postgresql:rw,noexec,nosuid,nodev,uid=70,gid=70,size=512m \
      --tmpfs /tmp:rw,noexec,nosuid,nodev,size=64m \
      -e POSTGRES_USER=postgres \
      -e "POSTGRES_PASSWORD=$pw" \
      -e POSTGRES_DB=ppm \
      -e POSTGRES_TLS=off \
      -p "127.0.0.1:${port}:5432" \
      ppm-pg-plpgsql-check:local
    wait_pg "$name" ppm
    ;;
  plcheck-down)
    name="${1:-${CI_PLCHECK_CONTAINER:-ppm-ci-plcheck}}"
    podman rm -f "$name" >/dev/null 2>&1 || true
    ;;
  *)
    echo "Usage: $0 {postgres-up|postgres-down|redis-up|redis-down|plcheck-up|plcheck-down} ..." >&2
    exit 2
    ;;
esac
