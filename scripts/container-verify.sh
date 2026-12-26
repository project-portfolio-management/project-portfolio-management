#!/bin/sh
# Verify a portable OCI release bundle against a separately trusted Ed25519 public key.
#
# Checks:
# 1. release-manifest-linux-<arch>.json.sig verifies cleanly with --public-key (Ed25519 rawin via OpenSSL).
# 2. SHA256SUMS-linux-<arch> matches every listed file in the bundle directory.
# 3. The SHA-256 digests of the OCI archive, provenance statement, and optional SBOM match the
#    signed values recorded inside release-manifest-linux-<arch>.json.
# 4. Walking index.json -> image manifest(s) -> config and every layer blob, every referenced blob
#    exists in blobs/sha256/, matches its declared size and SHA-256 digest, and no unreferenced
#    blob exists in blobs/sha256/.
# 5. With --load, imports the verified archive into local Podman storage without pulling from any registry.
#
# Usage:
#   scripts/container-verify.sh --bundle <dir> --public-key <pubkey.pem> [--arch amd64|arm64] [--load]
set -eu

BUNDLE_DIR=""
PUBKEY=""
ARCH=""
DO_LOAD=0

while [ "$#" -gt 0 ]; do
  case "$1" in
    --bundle) shift; BUNDLE_DIR="$1" ;;
    --public-key) shift; PUBKEY="$1" ;;
    --arch) shift; ARCH="$1" ;;
    --load) DO_LOAD=1 ;;
    -h|--help)
      sed -n '2,15p' "$0" | sed 's/^# \{0,1\}//'
      exit 0
      ;;
    *) echo "container-verify: unknown argument: $1" >&2; exit 2 ;;
  esac
  shift
done

[ -n "$BUNDLE_DIR" ] && [ -d "$BUNDLE_DIR" ] || { echo "container-verify: --bundle directory required" >&2; exit 2; }
[ -n "$PUBKEY" ] && [ -r "$PUBKEY" ] || { echo "container-verify: readable --public-key PEM required" >&2; exit 2; }

BUNDLE_ABS="$(cd "$BUNDLE_DIR" && pwd)"

verify_one() {
  manifest_name="$1"
  sums_name="$2"
  sig_name="${manifest_name}.sig"

  for req in "$sums_name" "$manifest_name" "$sig_name"; do
    [ -f "$BUNDLE_ABS/$req" ] || { echo "container-verify: missing required file: $req" >&2; exit 1; }
  done

  # 1. Verify Ed25519 signature over the release manifest before trusting any field inside it.
  openssl pkeyutl -verify -rawin \
    -pubin -inkey "$PUBKEY" \
    -in "$BUNDLE_ABS/$manifest_name" \
    -sigfile "$BUNDLE_ABS/$sig_name" >/dev/null || {
    echo "container-verify: FAIL signature verification against $PUBKEY ($manifest_name)" >&2
    exit 1
  }

  # 2. Verify checksum file.
  (
    cd "$BUNDLE_ABS"
    if command -v sha256sum >/dev/null 2>&1; then
      sha256sum -c "$sums_name" >/dev/null
    else
      shasum -a 256 -c "$sums_name" >/dev/null
    fi
  ) || {
    echo "container-verify: FAIL $sums_name mismatch" >&2
    exit 1
  }

  # 3 & 4. Verify signed file hashes, provenance binding, and every referenced OCI config and layer blob.
  archive_name="$(python3 - "$BUNDLE_ABS" "$manifest_name" <<'PY'
import hashlib, json, sys, tarfile
from pathlib import Path

bundle = Path(sys.argv[1])
manifest_name = sys.argv[2]
manifest = json.loads((bundle / manifest_name).read_text(encoding="utf-8"))

if manifest.get("schema") != "ppm-oci-release/v1":
    raise SystemExit(f"unexpected manifest schema: {manifest.get('schema')}")

def file_sha256(path: Path) -> str:
    h = hashlib.sha256()
    with path.open("rb") as fh:
        for chunk in iter(lambda: fh.read(1024 * 1024), b""):
            h.update(chunk)
    return h.hexdigest()

want_digest = manifest["manifestDigest"]
if not want_digest.startswith("sha256:"):
    raise SystemExit(f"invalid manifestDigest: {want_digest}")
want_hex = want_digest.removeprefix("sha256:")

archive_name = manifest["archive"]
archive_path = bundle / archive_name
if not archive_path.is_file():
    raise SystemExit(f"missing OCI archive: {archive_name}")
if "archiveSha256" in manifest and file_sha256(archive_path) != manifest["archiveSha256"]:
    raise SystemExit(f"OCI archive sha256 does not match signed manifest ({archive_name})")

prov_name = manifest["provenance"]
prov_path = bundle / prov_name
if not prov_path.is_file():
    raise SystemExit(f"missing provenance file: {prov_name}")
if "provenanceSha256" in manifest and file_sha256(prov_path) != manifest["provenanceSha256"]:
    raise SystemExit(f"provenance sha256 does not match signed manifest ({prov_name})")
prov = json.loads(prov_path.read_text(encoding="utf-8"))

sbom_name = manifest.get("sbom")
if sbom_name:
    sbom_path = bundle / sbom_name
    if not sbom_path.is_file():
        raise SystemExit(f"missing SBOM file: {sbom_name}")
    if manifest.get("sbomSha256") and file_sha256(sbom_path) != manifest["sbomSha256"]:
        raise SystemExit(f"SBOM sha256 does not match signed manifest ({sbom_name})")

subjects = prov.get("subject") or []
if not any((s.get("digest") or {}).get("sha256") == want_hex for s in subjects):
    raise SystemExit("provenance subject digest does not match release manifest")

def norm_name(name: str) -> str:
    return name.removeprefix("./")

with tarfile.open(archive_path, "r:*") as tf:
    members = {norm_name(m.name): m for m in tf.getmembers() if m.isfile()}

    def read_blob(digest: str, expected_size: int | None = None) -> bytes:
        if not isinstance(digest, str) or not digest.startswith("sha256:"):
            raise SystemExit(f"unsupported blob digest algorithm: {digest}")
        hex_digest = digest.removeprefix("sha256:")
        key = f"blobs/sha256/{hex_digest}"
        info = members.get(key)
        if info is None:
            raise SystemExit(f"missing OCI blob {key}")
        fh = tf.extractfile(info)
        if fh is None:
            raise SystemExit(f"unreadable OCI blob {key}")
        data = fh.read()
        if expected_size is not None and len(data) != expected_size:
            raise SystemExit(f"OCI blob size mismatch for {key}: got {len(data)}, expected {expected_size}")
        actual = hashlib.sha256(data).hexdigest()
        if actual != hex_digest:
            raise SystemExit(f"corrupt OCI blob {key}: computed {actual}")
        referenced.add(key)
        return data

    idx_info = members.get("index.json")
    if idx_info is None:
        raise SystemExit("OCI archive lacks index.json")
    idx_fh = tf.extractfile(idx_info)
    idx = json.load(idx_fh)
    entries = idx.get("manifests") or []
    if not entries:
        raise SystemExit("OCI archive index.json has no manifests")
    if entries[0]["digest"] != want_digest:
        raise SystemExit(f"OCI archive digest {entries[0]['digest']} != manifest {want_digest}")

    referenced: set[str] = set()
    visited: set[str] = set()

    def walk_descriptor(desc: dict) -> None:
        digest = desc["digest"]
        if digest in visited:
            return
        visited.add(digest)
        size = desc.get("size")
        raw = read_blob(digest, size)
        media = desc.get("mediaType", "")
        if media in (
            "application/vnd.oci.image.index.v1+json",
            "application/vnd.docker.distribution.manifest.list.v2+json",
        ):
            sub_index = json.loads(raw)
            for child in sub_index.get("manifests") or []:
                walk_descriptor(child)
        elif media in (
            "application/vnd.oci.image.manifest.v1+json",
            "application/vnd.docker.distribution.manifest.v2+json",
        ):
            img_manifest = json.loads(raw)
            cfg = img_manifest.get("config")
            if cfg:
                read_blob(cfg["digest"], cfg.get("size"))
            for layer in img_manifest.get("layers") or []:
                read_blob(layer["digest"], layer.get("size"))

    for entry in entries:
        walk_descriptor(entry)

    all_blobs = {k for k in members if k.startswith("blobs/sha256/")}
    extra = sorted(all_blobs - referenced)
    if extra:
        raise SystemExit(f"unreferenced OCI blob(s) in archive: {extra}")

print(archive_name)
PY
)"

  if [ "$DO_LOAD" = "1" ]; then
    podman load -i "$BUNDLE_ABS/$archive_name"
  fi

  echo "PASS: verified OCI release bundle $BUNDLE_ABS ($archive_name)"
}

found=0
if [ -n "$ARCH" ]; then
  verify_one "release-manifest-linux-${ARCH}.json" "SHA256SUMS-linux-${ARCH}"
  found=1
else
  for m in "$BUNDLE_ABS"/release-manifest-linux-*.json; do
    [ -f "$m" ] || continue
    base="$(basename "$m")"
    suffix="${base#release-manifest-}"
    suffix="${suffix%.json}"
    verify_one "$base" "SHA256SUMS-${suffix}"
    found=1
  done
  if [ "$found" = "0" ] && [ -f "$BUNDLE_ABS/release-manifest.json" ]; then
    verify_one "release-manifest.json" "SHA256SUMS"
    found=1
  fi
fi

[ "$found" = "1" ] || { echo "container-verify: no release manifest found in $BUNDLE_ABS" >&2; exit 1; }
