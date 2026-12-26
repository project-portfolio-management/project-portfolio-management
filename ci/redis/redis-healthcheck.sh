#!/bin/sh
set -eu
pw_file="${REDIS_PASSWORD_FILE:-${REDISCLI_AUTH_FILE:-}}"
if [ -n "$pw_file" ]; then
  [ -r "$pw_file" ] || exit 1
  pw="$(cat "$pw_file")"
  REDISCLI_AUTH="${pw%"${pw##*[![:cntrl:]]}"}"
  export REDISCLI_AUTH
fi
redis-cli ping | grep -q PONG
