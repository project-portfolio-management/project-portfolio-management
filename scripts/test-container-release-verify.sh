#!/usr/bin/env bash
# Container-free test for scripts/container-verify.sh: proves valid Ed25519-signed OCI bundles pass
# and wrong keys, tampered OCI archives/layers, unreferenced blobs, mismatched provenance digests,
# and missing signatures all fail.
#
# Usage: bash scripts/test-container-release-verify.sh
set -euo pipefail

HERE="$(cd "$(dirname "$0")" && pwd)"
VERIFY="$HERE/container-verify.sh"

tmp="$(mktemp -d "${TMPDIR:-/tmp}/ppm-release-verify-test.XXXXXX")"
trap 'rm -rf "$tmp"' EXIT

sha256_file() {
  if command -v sha256sum >/dev/null 2>&1; then sha256sum "$1" | awk '{print $1}'; else shasum -a 256 "$1" | awk '{print $1}'; fi
}

# Generate two independent Ed25519 keypairs (A = trusted signer, B = wrong signer).
openssl genpkey -algorithm ED25519 -out "$tmp/a-priv.pem" >/dev/null 2>&1
openssl pkey -in "$tmp/a-priv.pem" -pubout -out "$tmp/a-pub.pem" >/dev/null 2>&1
openssl genpkey -algorithm ED25519 -out "$tmp/b-priv.pem" >/dev/null 2>&1
openssl pkey -in "$tmp/b-priv.pem" -pubout -out "$tmp/b-pub.pem" >/dev/null 2>&1

write_checksums() {
  dir="$1"
  (
    cd "$dir"
    if command -v sha256sum >/dev/null 2>&1; then
      sha256sum sample-linux-amd64.oci.tar provenance-linux-amd64.intoto.json release-manifest-linux-amd64.json release-manifest-linux-amd64.json.sig > SHA256SUMS-linux-amd64
    else
      shasum -a 256 sample-linux-amd64.oci.tar provenance-linux-amd64.intoto.json release-manifest-linux-amd64.json release-manifest-linux-amd64.json.sig > SHA256SUMS-linux-amd64
    fi
  )
}

build_bundle() {
  dir="$1"
  mkdir -p "$dir/oci/blobs/sha256"
  printf '{"architecture":"amd64","os":"linux"}' > "$tmp/config.json"
  cfg_hex="$(sha256_file "$tmp/config.json")"
  cfg_size="$(wc -c < "$tmp/config.json" | tr -d ' ')"
  cp "$tmp/config.json" "$dir/oci/blobs/sha256/$cfg_hex"

  printf 'layer-bytes-v1' > "$tmp/layer.bin"
  layer_hex="$(sha256_file "$tmp/layer.bin")"
  layer_size="$(wc -c < "$tmp/layer.bin" | tr -d ' ')"
  cp "$tmp/layer.bin" "$dir/oci/blobs/sha256/$layer_hex"

  printf '{"schemaVersion":2,"mediaType":"application/vnd.oci.image.manifest.v1+json","config":{"mediaType":"application/vnd.oci.image.config.v1+json","digest":"sha256:%s","size":%d},"layers":[{"mediaType":"application/vnd.oci.image.layer.v1.tar","digest":"sha256:%s","size":%d}]}' \
    "$cfg_hex" "$cfg_size" "$layer_hex" "$layer_size" > "$tmp/manifest.json"
  digest_hex="$(sha256_file "$tmp/manifest.json")"
  cp "$tmp/manifest.json" "$dir/oci/blobs/sha256/$digest_hex"
  printf '{"imageLayoutVersion":"1.0.0"}\n' > "$dir/oci/oci-layout"
  printf '{"schemaVersion":2,"manifests":[{"mediaType":"application/vnd.oci.image.manifest.v1+json","digest":"sha256:%s","size":%d}]}\n' \
    "$digest_hex" "$(wc -c < "$tmp/manifest.json" | tr -d ' ')" > "$dir/oci/index.json"
  tar -cf "$dir/sample-linux-amd64.oci.tar" -C "$dir/oci" .
  rm -rf "$dir/oci"

  archive_sha="$(sha256_file "$dir/sample-linux-amd64.oci.tar")"
  printf '{"_type":"https://in-toto.io/Statement/v1","subject":[{"name":"sample-linux-amd64.oci.tar","digest":{"sha256":"%s"}}],"predicateType":"https://slsa.dev/provenance/v1","predicate":{}}\n' \
    "$digest_hex" > "$dir/provenance-linux-amd64.intoto.json"
  prov_sha="$(sha256_file "$dir/provenance-linux-amd64.intoto.json")"
  printf '{"schema":"ppm-oci-release/v1","version":"0.4.1","architecture":"amd64","revision":"deadbeef","manifestDigest":"sha256:%s","archive":"sample-linux-amd64.oci.tar","archiveSha256":"%s","provenance":"provenance-linux-amd64.intoto.json","provenanceSha256":"%s","sbom":null,"sbomSha256":null,"signingKeyId":"test-a","createdAt":"2026-12-25T00:00:00Z"}\n' \
    "$digest_hex" "$archive_sha" "$prov_sha" > "$dir/release-manifest-linux-amd64.json"
  openssl pkeyutl -sign -rawin -inkey "$tmp/a-priv.pem" -in "$dir/release-manifest-linux-amd64.json" -out "$dir/release-manifest-linux-amd64.json.sig"
  write_checksums "$dir"
}

# 1. Valid signed bundle passes (auto-detect and explicit --arch).
build_bundle "$tmp/good"
sh "$VERIFY" --bundle "$tmp/good" --public-key "$tmp/a-pub.pem" >/dev/null
sh "$VERIFY" --bundle "$tmp/good" --arch amd64 --public-key "$tmp/a-pub.pem" >/dev/null

# 2. Wrong public key fails.
if sh "$VERIFY" --bundle "$tmp/good" --public-key "$tmp/b-pub.pem" >/dev/null 2>&1; then
  echo "FAIL: wrong public key was accepted" >&2
  exit 1
fi

# 3. Missing signature fails.
cp -r "$tmp/good" "$tmp/nosig"
rm -f "$tmp/nosig/release-manifest-linux-amd64.json.sig"
if sh "$VERIFY" --bundle "$tmp/nosig" --public-key "$tmp/a-pub.pem" >/dev/null 2>&1; then
  echo "FAIL: missing signature was accepted" >&2
  exit 1
fi

# 4. Tampered archive fails.
cp -r "$tmp/good" "$tmp/tampered"
printf 'x' >> "$tmp/tampered/sample-linux-amd64.oci.tar"
if sh "$VERIFY" --bundle "$tmp/tampered" --public-key "$tmp/a-pub.pem" >/dev/null 2>&1; then
  echo "FAIL: tampered archive was accepted" >&2
  exit 1
fi

# 5. Tampered layer blob + rewritten SHA256SUMS (without re-signing) fails.
cp -r "$tmp/good" "$tmp/badlayer"
mkdir -p "$tmp/badlayer-extract"
tar -xf "$tmp/badlayer/sample-linux-amd64.oci.tar" -C "$tmp/badlayer-extract"
layer_hex="$(sha256_file "$tmp/layer.bin")"
printf 'layer-bytes-XX' > "$tmp/badlayer-extract/blobs/sha256/$layer_hex"
tar -cf "$tmp/badlayer/sample-linux-amd64.oci.tar" -C "$tmp/badlayer-extract" .
write_checksums "$tmp/badlayer"
if sh "$VERIFY" --bundle "$tmp/badlayer" --public-key "$tmp/a-pub.pem" >/dev/null 2>&1; then
  echo "FAIL: tampered layer blob with rewritten SHA256SUMS was accepted" >&2
  exit 1
fi

# 6. Mismatched provenance digest fails even when re-checksummed.
cp -r "$tmp/good" "$tmp/badprov"
printf '{"_type":"https://in-toto.io/Statement/v1","subject":[{"name":"sample-linux-amd64.oci.tar","digest":{"sha256":"%064d"}}],"predicateType":"https://slsa.dev/provenance/v1","predicate":{}}\n' 0 > "$tmp/badprov/provenance-linux-amd64.intoto.json"
write_checksums "$tmp/badprov"
if sh "$VERIFY" --bundle "$tmp/badprov" --public-key "$tmp/a-pub.pem" >/dev/null 2>&1; then
  echo "FAIL: mismatched provenance digest was accepted" >&2
  exit 1
fi

# 7. Unreferenced blob fails even if signed manifest matches archive sha256.
cp -r "$tmp/good" "$tmp/extrablob"
mkdir -p "$tmp/extrablob-extract"
tar -xf "$tmp/extrablob/sample-linux-amd64.oci.tar" -C "$tmp/extrablob-extract"
printf 'rogue' > "$tmp/extrablob-extract/blobs/sha256/$(printf '%064d' 1)"
tar -cf "$tmp/extrablob/sample-linux-amd64.oci.tar" -C "$tmp/extrablob-extract" .
extra_archive_sha="$(sha256_file "$tmp/extrablob/sample-linux-amd64.oci.tar")"
python3 - "$tmp/extrablob/release-manifest-linux-amd64.json" "$extra_archive_sha" <<'PY'
import json, sys
from pathlib import Path
p = Path(sys.argv[1])
doc = json.loads(p.read_text())
doc["archiveSha256"] = sys.argv[2]
p.write_text(json.dumps(doc))
PY
openssl pkeyutl -sign -rawin -inkey "$tmp/a-priv.pem" -in "$tmp/extrablob/release-manifest-linux-amd64.json" -out "$tmp/extrablob/release-manifest-linux-amd64.json.sig"
write_checksums "$tmp/extrablob"
if sh "$VERIFY" --bundle "$tmp/extrablob" --public-key "$tmp/a-pub.pem" >/dev/null 2>&1; then
  echo "FAIL: archive with unreferenced blob was accepted" >&2
  exit 1
fi

echo "CONTAINER RELEASE VERIFY TEST PASSED"
