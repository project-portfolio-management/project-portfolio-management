#!/bin/sh
# Smoke-test the shared minimal Debian 13 (trixie) base image under strict runtime limits.
#
# Usage:
#   ci/debian-base/test.sh [image-tag]
set -eu

BASE_TAG="${1:-localhost/ppm-debian-base:local}"

podman run --rm \
  --read-only \
  --cap-drop=ALL \
  --security-opt=no-new-privileges \
  --user 65534:65534 \
  --entrypoint /bin/sh \
  "$BASE_TAG" \
  -ceu '
    grep -q "^VERSION_CODENAME=trixie$" /etc/os-release || { echo "expected Debian trixie in /etc/os-release" >&2; exit 1; }
    test -s /etc/ssl/certs/ca-certificates.crt || { echo "missing CA bundle" >&2; exit 1; }
    test -f /usr/share/zoneinfo/UTC || { echo "missing UTC timezone data" >&2; exit 1; }
    test -f /usr/share/keyrings/debian-archive-keyring.gpg || { echo "missing debian-archive-keyring.gpg" >&2; exit 1; }
    for tool in gcc cc rustc cargo node npm pnpm curl; do
      if command -v "$tool" >/dev/null 2>&1; then
        echo "unexpected tool in base image: $tool" >&2
        exit 1
      fi
    done
    echo "debian-base checks passed (trixie, CA certs, tzdata, keyring, no compilers)"
  '
