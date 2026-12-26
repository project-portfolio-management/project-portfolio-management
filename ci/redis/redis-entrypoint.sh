#!/bin/sh
# Non-root Redis 8 entrypoint (UID/GID 999:999) with *_FILE secret mount support.
# Writes /tmp/redis.conf mode 0600 so the password never appears on the redis-server command line.
set -eu

pw=""
if [ -n "${REDIS_PASSWORD_FILE:-}" ] && [ -n "${REDISCLI_AUTH:-}" ]; then
  echo "redis: set either REDIS_PASSWORD_FILE or REDISCLI_AUTH, not both" >&2
  exit 1
fi
if [ -n "${REDISCLI_AUTH_FILE:-}" ] && [ -n "${REDISCLI_AUTH:-}" ]; then
  echo "redis: set either REDISCLI_AUTH_FILE or REDISCLI_AUTH, not both" >&2
  exit 1
fi
if [ -n "${REDIS_PASSWORD_FILE:-}" ] && [ -n "${REDISCLI_AUTH_FILE:-}" ]; then
  echo "redis: set either REDIS_PASSWORD_FILE or REDISCLI_AUTH_FILE, not both" >&2
  exit 1
fi

pw_file="${REDIS_PASSWORD_FILE:-${REDISCLI_AUTH_FILE:-}}"
if [ -n "$pw_file" ]; then
  [ -r "$pw_file" ] || { echo "redis: secret file is not readable" >&2; exit 1; }
  pw="$(cat "$pw_file")"
  pw="${pw%"${pw##*[![:cntrl:]]}"}"
elif [ -n "${REDISCLI_AUTH:-}" ]; then
  pw="$REDISCLI_AUTH"
fi

case "$pw" in
  "" | *[!A-Za-z0-9_.~-]*)
    echo "redis: set PPM_REDIS_PASSWORD (or REDIS_PASSWORD_FILE), of letters, digits and _ . ~ - only (it is part of an address)" >&2
    exit 1
    ;;
esac

umask 077
printf 'bind 0.0.0.0\nprotected-mode yes\nport 6379\ndir /tmp\nsave ""\nappendonly no\nmaxmemory %s\nmaxmemory-policy allkeys-lru\nrequirepass %s\n' \
  "${REDIS_MAXMEMORY:-128mb}" "$pw" > /tmp/redis.conf
unset pw

if [ "${1:-}" = "redis-server" ]; then
  shift
fi
exec redis-server /tmp/redis.conf "$@"
