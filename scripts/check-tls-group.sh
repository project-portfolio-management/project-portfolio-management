#!/bin/sh
# Does a TLS server agree the post-quantum hybrid X25519MLKEM768? (spec/post-quantum-cryptography/inventory.md, PQC-5)
#
#   scripts/check-tls-group.sh host:port              a TLS server (a reverse proxy, an identity provider, a webhook)
#   scripts/check-tls-group.sh host:port postgres     PostgreSQL (STARTTLS); `smtp` likewise
#
# Exit 0: the server agreed the hybrid. Exit 1: it did not. Exit 2: this machine's openssl is older than 3.5.
# It tests the server only, and only the one hop to it.
set -eu
[ $# -ge 1 ] || { echo "usage: $0 host:port [starttls-protocol]" >&2; exit 2; }
openssl=${OPENSSL:-openssl}
if ! "$openssl" list -tls-groups 2>/dev/null | grep -q X25519MLKEM768; then
    echo "check-tls-group: $("$openssl" version) has no X25519MLKEM768; set OPENSSL to 3.5 or later" >&2
    exit 2
fi
starttls=${2:+-starttls $2}
# shellcheck disable=SC2086 # two words, or none
out=$("$openssl" s_client -connect "$1" $starttls -tls1_3 -groups X25519MLKEM768 </dev/null 2>&1) || true
if printf '%s\n' "$out" | grep -q 'Negotiated TLS1.3 group: X25519MLKEM768'; then
    echo "$1: X25519MLKEM768"
else
    echo "$1: the hybrid was NOT agreed" >&2
    exit 1
fi
