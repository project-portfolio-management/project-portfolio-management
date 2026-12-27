#!/bin/sh
# Exercise the real images without sharing service names or ports with another run.
set -eu
cd "$(dirname "$0")/.."
export CI_PG_CONTAINER="ppm-ci-test-pg-$$" CI_PLCHECK_CONTAINER="ppm-ci-test-pl-$$"
service() { sh scripts/ci-service.sh "$@"; }
cleanup() {
  service postgres-down
  service plcheck-down
}
trap cleanup EXIT
for kind in postgres plcheck; do
  if [ "$kind" = postgres ]; then
    name=$CI_PG_CONTAINER
    service postgres-up ppm 0
  else
    name=$CI_PLCHECK_CONTAINER
    service plcheck-up 0
  fi
  volume=$(podman inspect --format '{{range .Mounts}}{{if eq .Destination "/var/lib/postgresql"}}{{.Name}}{{end}}{{end}}' "$name")
  test -n "$volume"
  test "$(podman inspect --format '{{.HostConfig.ReadonlyRootfs}}' "$name")" = true
  test "$(podman exec "$name" id -u)" = 70
  podman exec -e PGPASSWORD=postgres "$name" psql -h 127.0.0.1 -U postgres -d ppm -v ON_ERROR_STOP=1 -c 'CREATE TABLE ready (id integer)'
  service "$kind-down"
  if podman volume exists "$volume"; then echo "volume left behind" >&2; exit 1; else test "$?" -eq 1; fi
done
