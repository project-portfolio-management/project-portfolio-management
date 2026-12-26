#!/bin/sh
# Build the shared minimal Debian 13 (trixie) base image from signed Debian packages.
#
# Usage:
#   ci/debian-base/build.sh [--manifest-out <path>] [--tag <image>]
#
# Environment:
#   DEBIAN_SUITE            Debian suite (default: trixie)
#   DEBIAN_MIRROR           Signed Debian archive mirror (default: https://deb.debian.org/debian)
#   DEBIAN_SECURITY_MIRROR  Debian security mirror (default: https://security.debian.org/debian-security)
#   BASE_TAG                Output OCI image tag (default: localhost/ppm-debian-base:local)
#   MANIFEST_OUT            Optional path for dpkg-query package manifest output
#
# On Linux with mmdebstrap installed, this builds directly from Debian's signed packages
# with zero container registry pulls and commits an OCI image with Buildah (or Podman).
# Elsewhere (for example macOS), it builds ci/debian-base/Containerfile inside Podman.
set -eu

REPO_ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
SUITE="${DEBIAN_SUITE:-trixie}"
MIRROR="${DEBIAN_MIRROR:-https://deb.debian.org/debian}"
SECURITY_MIRROR="${DEBIAN_SECURITY_MIRROR:-https://security.debian.org/debian-security}"
BASE_TAG="${BASE_TAG:-localhost/ppm-debian-base:local}"
MANIFEST_OUT="${MANIFEST_OUT:-}"

while [ "$#" -gt 0 ]; do
  case "$1" in
    --manifest-out)
      shift
      MANIFEST_OUT="$1"
      ;;
    --tag)
      shift
      BASE_TAG="$1"
      ;;
    -h|--help)
      sed -n '2,16p' "$0" | sed 's/^# \{0,1\}//'
      exit 0
      ;;
    *)
      echo "ci/debian-base/build.sh: unknown argument: $1" >&2
      exit 2
      ;;
  esac
  shift
done

PACKAGES="$(grep -vE '^[[:space:]]*(#|$)' "$REPO_ROOT/ci/debian-base/packages.txt" | paste -sd, -)"
[ -n "$PACKAGES" ] || { echo "ci/debian-base/build.sh: empty packages.txt" >&2; exit 1; }

if command -v mmdebstrap >/dev/null 2>&1 && [ "$(uname -s)" = "Linux" ]; then
  KEYRING="/usr/share/keyrings/debian-archive-keyring.gpg"
  [ -r "$KEYRING" ] || { echo "ci/debian-base/build.sh: missing $KEYRING (install debian-archive-keyring)" >&2; exit 1; }
  tmp="$(mktemp -d "${TMPDIR:-/tmp}/ppm-debian-base.XXXXXX")"
  trap 'rm -rf "$tmp"' EXIT

  mmdebstrap \
    --mode=fakeroot \
    --variant=apt \
    --keyring="$KEYRING" \
    --include="$PACKAGES" \
    --customize-hook="rm -rf \"\$1\"/var/lib/apt/lists/* \"\$1\"/var/cache/apt/archives/*.deb" \
    --customize-hook="printf 'deb %s %s main\ndeb %s %s-updates main\ndeb %s %s-security main\n' '$MIRROR' '$SUITE' '$MIRROR' '$SUITE' '$SECURITY_MIRROR' '$SUITE' > \"\$1\"/etc/apt/sources.list" \
    --customize-hook="cp /etc/resolv.conf \"\$1\"/etc/resolv.conf && chroot \"\$1\" apt-get update && DEBIAN_FRONTEND=noninteractive chroot \"\$1\" apt-get dist-upgrade -y --no-install-recommends && rm -rf \"\$1\"/var/lib/apt/lists/* \"\$1\"/var/cache/apt/archives/*.deb && : > \"\$1\"/etc/resolv.conf" \
    "$SUITE" \
    "$tmp/rootfs.tar" \
    "$MIRROR"

  mkdir -p "$tmp/rootfs"
  tar -xf "$tmp/rootfs.tar" -C "$tmp/rootfs" --exclude='./dev/*'
  mkdir -p "$tmp/rootfs/dev" "$tmp/rootfs/proc" "$tmp/rootfs/sys" "$tmp/rootfs/tmp"
  chmod 1777 "$tmp/rootfs/tmp"

  if [ -n "$MANIFEST_OUT" ]; then
    mkdir -p "$(dirname "$MANIFEST_OUT")"
    if [ -r "$tmp/rootfs/var/lib/dpkg/status" ]; then
      awk '
        /^Package: / { pkg = $2 }
        /^Version: / { ver = $2 }
        /^Architecture: / { arch = $2 }
        /^$/ && pkg != "" { print pkg "\t" ver "\t" arch; pkg=""; ver=""; arch="" }
        END { if (pkg != "") print pkg "\t" ver "\t" arch }
      ' "$tmp/rootfs/var/lib/dpkg/status" | sort > "$MANIFEST_OUT"
    fi
  fi

  if command -v buildah >/dev/null 2>&1; then
    ctr="$(buildah from scratch)"
    cleanup_ctr() { buildah rm "$ctr" >/dev/null 2>&1 || true; rm -rf "$tmp"; }
    trap cleanup_ctr EXIT
    buildah copy "$ctr" "$tmp/rootfs" /
    buildah config \
      --label "org.opencontainers.image.title=ppm-debian-base" \
      --label "org.opencontainers.image.description=Minimal Debian ${SUITE} base built with mmdebstrap" \
      --label "org.opencontainers.image.source=https://github.com/project-portfolio-management/project-portfolio-management" \
      --cmd '["/usr/bin/apt-get", "--version"]' \
      "$ctr"
    buildah commit --format oci "$ctr" "$BASE_TAG"
  else
    tar -cf "$tmp/clean-rootfs.tar" -C "$tmp/rootfs" .
    cat > "$tmp/Containerfile" <<'EOF'
FROM scratch
ADD clean-rootfs.tar /
CMD ["/usr/bin/apt-get", "--version"]
EOF
    podman build --format oci \
      --label "org.opencontainers.image.title=ppm-debian-base" \
      --label "org.opencontainers.image.description=Minimal Debian base built with mmdebstrap" \
      -t "$BASE_TAG" -f "$tmp/Containerfile" "$tmp"
  fi
else
  podman build --format oci \
    --build-arg "DEBIAN_SUITE=$SUITE" \
    --build-arg "DEBIAN_MIRROR=$MIRROR" \
    --build-arg "DEBIAN_SECURITY_MIRROR=$SECURITY_MIRROR" \
    -t "$BASE_TAG" \
    -f "$REPO_ROOT/ci/debian-base/Containerfile" \
    "$REPO_ROOT"
  if [ -n "$MANIFEST_OUT" ]; then
    mkdir -p "$(dirname "$MANIFEST_OUT")"
    podman run --rm --read-only --cap-drop=ALL --security-opt=no-new-privileges \
      --user 65534:65534 "$BASE_TAG" \
      /usr/bin/dpkg-query -W -f='${Package}\t${Version}\t${Architecture}\n' | sort > "$MANIFEST_OUT"
  fi
fi

echo "built $BASE_TAG"
