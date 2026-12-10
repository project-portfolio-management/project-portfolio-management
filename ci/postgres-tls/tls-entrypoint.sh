#!/bin/sh
# Make the server's self-signed certificate once, on the data volume, then hand over to the upstream entrypoint.
# It lives beside the data (not in it), so a new certificate is only made for a new volume.
set -eu

# A new major version keeps its cluster in /var/lib/postgresql/<major>/docker, so on a volume an older major wrote it would
# silently start a second, empty database beside the old one. Refuse that unless told to (PPM_ALLOW_NEW_CLUSTER=1).
major="${PG_MAJOR:-}"
if [ -n "$major" ] && [ ! -s "/var/lib/postgresql/$major/docker/PG_VERSION" ]; then
    for v in /var/lib/postgresql/*/docker/PG_VERSION; do
        [ -s "$v" ] || continue
        echo "tls-entrypoint: this volume holds a PostgreSQL $(cat "$v") cluster ($v) and no PostgreSQL $major one;" \
            "starting would create a new, empty database beside it. Upgrade it first" \
            "(operations/upgrade-and-migration.md, \"Upgrading PostgreSQL itself\"), or set PPM_ALLOW_NEW_CLUSTER=1" \
            "to start empty on purpose." >&2
        [ "${PPM_ALLOW_NEW_CLUSTER:-}" = 1 ] || exit 1
    done
fi

dir=/var/lib/postgresql/tls
if [ ! -s "$dir/server.key" ] || [ ! -s "$dir/server.crt" ]; then
    mkdir -p "$dir"
    openssl req -new -x509 -nodes -days 3650 -newkey ec -pkeyopt ec_paramgen_curve:prime256v1 \
        -subj "/CN=postgres" -addext "subjectAltName=DNS:postgres,DNS:localhost" \
        -keyout "$dir/server.key" -out "$dir/server.crt" 2>/dev/null
fi
chown -R postgres:postgres "$dir"
chmod 0700 "$dir"
chmod 0600 "$dir/server.key"
exec docker-entrypoint.sh "$@"
