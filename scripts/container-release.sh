#!/bin/sh
# Package, scan, generate provenance, sign, and optionally publish a portable OCI release bundle.
#
# Uses rootless Podman, Anchore Grype/Syft (via scripts/scan-vulnerabilities.py), and OpenSSL Ed25519
# signing with an independently controlled key (no Docker, no Google, no vendor-locked signing service).
# Signing is required by default; pass --allow-unsigned only for unprivileged CI matrix build jobs
# whose artifacts are signed in the downstream publish job.
#
# Usage:
#   scripts/container-release.sh --image <ref> --out <dir> --version <x.y.z> [--arch amd64|arm64]
#                                [--revision <sha>] [--sbom <path>] [--skip-scan]
#                                [--allow-unsigned] [--push <registry/repo:tag>]
#
# Environment:
#   PPM_RELEASE_SIGNING_KEY_FILE  Path to Ed25519 private key PEM for signing release-manifest-linux-<arch>.json
#   PPM_SIGNING_KEY_ID            Optional identifier recorded in release-manifest-linux-<arch>.json (default: maintainer-ed25519)
set -eu

REPO_ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$REPO_ROOT"

IMAGE=""
OUT_DIR=""
VERSION=""
ARCH=""
REVISION="$(git rev-parse HEAD 2>/dev/null || echo unknown)"
SBOM_FILE=""
SKIP_SCAN=0
ALLOW_UNSIGNED=0
PUSH_REF=""

while [ "$#" -gt 0 ]; do
  case "$1" in
    --image) shift; IMAGE="$1" ;;
    --out) shift; OUT_DIR="$1" ;;
    --version) shift; VERSION="$1" ;;
    --arch) shift; ARCH="$1" ;;
    --revision) shift; REVISION="$1" ;;
    --sbom) shift; SBOM_FILE="$1" ;;
    --skip-scan) SKIP_SCAN=1 ;;
    --allow-unsigned) ALLOW_UNSIGNED=1 ;;
    --push) shift; PUSH_REF="$1" ;;
    -h|--help)
      sed -n '2,16p' "$0" | sed 's/^# \{0,1\}//'
      exit 0
      ;;
    *) echo "container-release: unknown argument: $1" >&2; exit 2 ;;
  esac
  shift
done

[ -n "$IMAGE" ] || { echo "container-release: --image is required" >&2; exit 2; }
[ -n "$OUT_DIR" ] || { echo "container-release: --out is required" >&2; exit 2; }
[ -n "$VERSION" ] || { echo "container-release: --version is required" >&2; exit 2; }

if [ "$ALLOW_UNSIGNED" != "1" ] && [ -z "${PPM_RELEASE_SIGNING_KEY_FILE:-}" ]; then
  echo "container-release: PPM_RELEASE_SIGNING_KEY_FILE is required (or pass --allow-unsigned)" >&2
  exit 1
fi
if [ -n "${PPM_RELEASE_SIGNING_KEY_FILE:-}" ] && [ ! -r "$PPM_RELEASE_SIGNING_KEY_FILE" ]; then
  echo "container-release: signing key is not readable" >&2
  exit 1
fi

mkdir -p "$OUT_DIR"
OUT_ABS="$(cd "$OUT_DIR" && pwd)"

if [ -z "$ARCH" ]; then
  ARCH="$(podman info --format '{{.Host.Arch}}' 2>/dev/null || uname -m)"
fi
case "$ARCH" in
  x86_64|amd64) ARCH="amd64" ;;
  aarch64|arm64) ARCH="arm64" ;;
esac

sha256_hex() {
  if command -v sha256sum >/dev/null 2>&1; then
    sha256sum "$1" | awk '{print $1}'
  else
    shasum -a 256 "$1" | awk '{print $1}'
  fi
}

sha256() {
  if command -v sha256sum >/dev/null 2>&1; then sha256sum "$@"; else shasum -a 256 "$@"; fi
}

ARCHIVE_NAME="project-portfolio-management-service-${VERSION}-linux-${ARCH}.oci.tar"
ARCHIVE_PATH="${OUT_ABS}/${ARCHIVE_NAME}"
PROV_NAME="provenance-linux-${ARCH}.intoto.json"
MANIFEST_NAME="release-manifest-linux-${ARCH}.json"
SIG_NAME="release-manifest-linux-${ARCH}.json.sig"
SUMS_NAME="SHA256SUMS-linux-${ARCH}"

podman save --format oci-archive -o "$ARCHIVE_PATH" "$IMAGE"

# Compute the canonical OCI manifest digest from the portable archive's index.json.
MANIFEST_DIGEST="$(python3 - "$ARCHIVE_PATH" <<'PY'
import json, sys, tarfile
with tarfile.open(sys.argv[1], "r:*") as tf:
    f = None
    for cand in ("index.json", "./index.json"):
        try:
            f = tf.extractfile(cand)
            break
        except KeyError:
            continue
    if f is None:
        raise SystemExit("OCI archive lacks index.json")
    idx = json.load(f)
print(idx["manifests"][0]["digest"])
PY
)"
DIGEST_HEX="${MANIFEST_DIGEST#sha256:}"

# Run full release vulnerability scan (coverage check + fixable High/Critical + KEV + unfixed review gate).
if [ "$SKIP_SCAN" != "1" ]; then
  python3 "$REPO_ROOT/scripts/scan-vulnerabilities.py" image \
    "oci-archive:${ARCHIVE_PATH}" \
    --expect-app-type rust-crate \
    --config "$REPO_ROOT/governance/vulnerability-exceptions.toml" \
    --release
fi

SBOM_NAME=""
SBOM_SHA=""
if [ -n "$SBOM_FILE" ] && [ -f "$SBOM_FILE" ]; then
  SBOM_NAME="sbom-linux-${ARCH}.cdx.json"
  cp "$SBOM_FILE" "${OUT_ABS}/${SBOM_NAME}"
  SBOM_SHA="$(sha256_hex "${OUT_ABS}/${SBOM_NAME}")"
fi

ARCHIVE_SHA="$(sha256_hex "$ARCHIVE_PATH")"

# Generate SLSA v1.0 / in-toto provenance statement bound to the OCI manifest digest.
BUILD_TIME="$(date -u +%Y-%m-%dT%H:%M:%SZ)"
python3 - "$OUT_ABS/$PROV_NAME" "$VERSION" "$ARCH" "$REVISION" "$DIGEST_HEX" "$BUILD_TIME" "$ARCHIVE_NAME" <<'PY'
import json, sys
out, version, arch, revision, digest_hex, build_time, archive_name = sys.argv[1:]
doc = {
    "_type": "https://in-toto.io/Statement/v1",
    "subject": [
        {
            "name": archive_name,
            "digest": {"sha256": digest_hex},
        }
    ],
    "predicateType": "https://slsa.dev/provenance/v1",
    "predicate": {
        "buildDefinition": {
            "buildType": "https://project-portfolio-management.github.io/build-types/podman-oci/v1",
            "externalParameters": {
                "version": version,
                "architecture": arch,
                "containerfile": "project-portfolio-management-service-with-rust/Containerfile",
            },
            "resolvedDependencies": [
                {
                    "uri": "git+https://github.com/project-portfolio-management/project-portfolio-management",
                    "digest": {"gitCommit": revision},
                }
            ],
        },
        "runDetails": {
            "builder": {"id": "rootless-podman"},
            "metadata": {"finishedOn": build_time},
        },
    },
}
with open(out, "w", encoding="utf-8") as fh:
    json.dump(doc, fh, indent=2, sort_keys=True)
    fh.write("\n")
PY
PROV_SHA="$(sha256_hex "$OUT_ABS/$PROV_NAME")"

KEY_ID="${PPM_SIGNING_KEY_ID:-maintainer-ed25519}"
python3 - "$OUT_ABS/$MANIFEST_NAME" "$VERSION" "$ARCH" "$REVISION" "$MANIFEST_DIGEST" "$ARCHIVE_NAME" "$ARCHIVE_SHA" "$PROV_NAME" "$PROV_SHA" "$SBOM_NAME" "$SBOM_SHA" "$KEY_ID" "$BUILD_TIME" <<'PY'
import json, sys
(
    out, version, arch, revision, digest,
    archive_name, archive_sha,
    prov_name, prov_sha,
    sbom_name, sbom_sha,
    key_id, build_time,
) = sys.argv[1:]
doc = {
    "schema": "ppm-oci-release/v1",
    "version": version,
    "architecture": arch,
    "revision": revision,
    "manifestDigest": digest,
    "archive": archive_name,
    "archiveSha256": archive_sha,
    "provenance": prov_name,
    "provenanceSha256": prov_sha,
    "sbom": sbom_name or None,
    "sbomSha256": sbom_sha or None,
    "signingKeyId": key_id,
    "createdAt": build_time,
}
with open(out, "w", encoding="utf-8") as fh:
    json.dump(doc, fh, indent=2, sort_keys=True)
    fh.write("\n")
PY

if [ -n "${PPM_RELEASE_SIGNING_KEY_FILE:-}" ]; then
  openssl pkeyutl -sign -rawin \
    -inkey "$PPM_RELEASE_SIGNING_KEY_FILE" \
    -in "$OUT_ABS/$MANIFEST_NAME" \
    -out "$OUT_ABS/$SIG_NAME"
fi

(
  cd "$OUT_ABS"
  files="$ARCHIVE_NAME $PROV_NAME $MANIFEST_NAME"
  [ -n "$SBOM_NAME" ] && files="$files $SBOM_NAME"
  [ -f "$SIG_NAME" ] && files="$files $SIG_NAME"
  # shellcheck disable=SC2086
  sha256 $files > "$SUMS_NAME"
)

if [ -n "$PUSH_REF" ]; then
  if command -v skopeo >/dev/null 2>&1; then
    skopeo copy "oci-archive:${ARCHIVE_PATH}" "docker://${PUSH_REF}"
  else
    podman push "$IMAGE" "docker://${PUSH_REF}"
  fi
fi

echo "container-release: wrote bundle to $OUT_ABS (manifest digest $MANIFEST_DIGEST)"
