#!/bin/sh
# Non-root PostgreSQL 19 entrypoint (UID/GID 70:70) with optional TLS 1.3 (PQC-4) and *_FILE secret support.
#
# Initializes $PGDATA on first boot, creates POSTGRES_DB if needed, runs /docker-entrypoint-initdb.d/*,
# optionally creates a self-signed P-256 certificate in /var/lib/postgresql/tls (unless POSTGRES_TLS=off),
# and execs postgres without requiring root, CAP_SETUID, CAP_SETGID, or CAP_CHOWN.
set -eu

read_env_or_file() {
  var_name="$1"
  file_var_name="$2"
  eval "val=\${$var_name:-}"
  eval "file_path=\${$file_var_name:-}"
  if [ -n "$val" ] && [ -n "$file_path" ]; then
    echo "tls-entrypoint: set either $var_name or $file_var_name, not both" >&2
    exit 1
  fi
  if [ -n "$file_path" ]; then
    [ -r "$file_path" ] || { echo "tls-entrypoint: $file_var_name is not readable" >&2; exit 1; }
    val="$(cat "$file_path")"
    # Strip trailing newline(s) from secret mount files.
    val="${val%"${val##*[![:cntrl:]]}"}"
  fi
  printf '%s' "$val"
}

major="${PG_MAJOR:-19}"
pgdata="${PGDATA:-/var/lib/postgresql/${major}/docker}"
pguser="${POSTGRES_USER:-postgres}"
pgdb="${POSTGRES_DB:-$pguser}"
pgtls="${POSTGRES_TLS:-on}"

# Refuse an existing data volume written by another major version instead of silently initializing empty.
if [ ! -s "${pgdata}/PG_VERSION" ]; then
  for v in /var/lib/postgresql/*/docker/PG_VERSION; do
    [ -s "$v" ] || continue
    echo "tls-entrypoint: this volume holds a PostgreSQL $(cat "$v") cluster ($v) and no PostgreSQL ${major} one." \
      "PostgreSQL ${major} needs a new volume, and a restore of a backup into it; this one stays as it is" \
      "(operations/upgrade-and-migration.md, \"Upgrading PostgreSQL itself\")." >&2
    exit 1
  done
fi

# Refuse an existing volume written with a libc locale (such as Alpine musl en_US.utf8) that differs from Debian glibc C.UTF-8.
if [ -s "${pgdata}/PG_VERSION" ]; then
  existing_lc="$(pg_controldata -D "$pgdata" 2>/dev/null | sed -n 's/^LC_COLLATE:[[:space:]]*//p' || true)"
  if [ -z "$existing_lc" ] && [ -r "${pgdata}/postgresql.conf" ]; then
    existing_lc="$(sed -n "s/^[[:space:]]*lc_collate[[:space:]]*=[[:space:]]*'\([^']*\)'.*/\1/p" "${pgdata}/postgresql.conf" | tail -n 1 || true)"
  fi
  if [ -n "$existing_lc" ]; then
    case "$existing_lc" in
      C|POSIX|C.UTF-8|C.utf8) ;;
      *)
        echo "tls-entrypoint: this PostgreSQL volume uses locale '$existing_lc' (for example from the earlier Alpine musl image)." \
          "Starting Debian glibc PostgreSQL on a musl-collated cluster can corrupt text indexes." \
          "Back up with scripts/backup.sh on the previous image, create a fresh postgres-data volume, and restore with scripts/restore.sh" \
          "(operations/upgrade-and-migration.md, \"Moving PostgreSQL 19 from Alpine to Debian\")." >&2
        exit 1
        ;;
    esac
  fi
fi

if [ ! -s "${pgdata}/PG_VERSION" ]; then
  pgpassword="$(read_env_or_file POSTGRES_PASSWORD POSTGRES_PASSWORD_FILE)"
  if [ -z "$pgpassword" ]; then
    echo "tls-entrypoint: set POSTGRES_PASSWORD or POSTGRES_PASSWORD_FILE to initialize the database" >&2
    exit 1
  fi
  mkdir -p "$pgdata"
  chmod 0700 "$pgdata"
  umask 077
  pwfile="$(mktemp /tmp/pgpw.XXXXXX)"
  printf '%s' "$pgpassword" > "$pwfile"
  unset pgpassword
  if initdb --help 2>/dev/null | grep -q -- '--locale-provider'; then
    initdb --username="$pguser" --pwfile="$pwfile" --encoding=UTF8 --locale-provider=builtin --builtin-locale=C.UTF-8 --auth-host=scram-sha-256 --auth-local=trust -D "$pgdata"
  else
    initdb --username="$pguser" --pwfile="$pwfile" --encoding=UTF8 --locale=C.UTF-8 --auth-host=scram-sha-256 --auth-local=trust -D "$pgdata"
  fi
  rm -f "$pwfile"

  # Allow TCP connections from container networks with SCRAM-SHA-256.
  printf '\nhost all all all scram-sha-256\n' >> "${pgdata}/pg_hba.conf"

  pg_ctl -D "$pgdata" -o "-c listen_addresses='' -c unix_socket_directories=/tmp" -w start
  trap 'pg_ctl -D "$pgdata" -m fast -w stop >/dev/null 2>&1 || true' EXIT

  if [ "$pgdb" != "postgres" ]; then
    exists="$(printf '%s\n' "SELECT 1 FROM pg_database WHERE datname = :'db';" | psql -v ON_ERROR_STOP=1 --host=/tmp --username="$pguser" --dbname=postgres -v db="$pgdb" -At)"
    if [ "$exists" != "1" ]; then
      psql -v ON_ERROR_STOP=1 --host=/tmp --username="$pguser" --dbname=postgres -v db="$pgdb" <<'SQL'
SELECT format('CREATE DATABASE %I', :'db') \gexec
SQL
    fi
  fi

  if [ -d /docker-entrypoint-initdb.d ]; then
    for f in /docker-entrypoint-initdb.d/*; do
      [ -e "$f" ] || continue
      case "$f" in
        *.sql) psql -v ON_ERROR_STOP=1 --host=/tmp --username="$pguser" --dbname="$pgdb" -f "$f" ;;
        *.sh)  . "$f" ;;
      esac
    done
  fi

  pg_ctl -D "$pgdata" -m fast -w stop
  trap - EXIT
fi

if [ "$1" = "postgres" ]; then
  shift
  if [ "$pgtls" = "on" ]; then
    dir=/var/lib/postgresql/tls
    if [ ! -s "$dir/server.key" ] || [ ! -s "$dir/server.crt" ]; then
      mkdir -p "$dir"
      openssl req -new -x509 -nodes -days 3650 -newkey ec -pkeyopt ec_paramgen_curve:prime256v1 \
        -subj "/CN=postgres" -addext "subjectAltName=DNS:postgres,DNS:localhost" \
        -keyout "$dir/server.key" -out "$dir/server.crt" 2>/dev/null
    fi
    chmod 0700 "$dir"
    chmod 0600 "$dir/server.key"
    exec postgres -D "$pgdata" \
      -c listen_addresses='*' \
      -c unix_socket_directories=/tmp \
      -c ssl=on \
      -c ssl_cert_file="$dir/server.crt" \
      -c ssl_key_file="$dir/server.key" \
      -c ssl_min_protocol_version=TLSv1.3 \
      -c ssl_groups=X25519MLKEM768:X25519:prime256v1 \
      "$@"
  else
    exec postgres -D "$pgdata" \
      -c listen_addresses='*' \
      -c unix_socket_directories=/tmp \
      "$@"
  fi
fi

exec "$@"
