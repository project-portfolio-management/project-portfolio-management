#!/usr/bin/env bash
# The weekly rescan (AU-282): the base-image pins, and the image of the latest release, by its digest.
#
#   scripts/rescan-released.sh pins             fail on an outdated pin, a query that failed, or no verdict
#   scripts/rescan-released.sh fetch DIR [IMAGE]  save IMAGE, or else the image the latest release names, into DIR, an
#                                               archive for each architecture it is released for (needs `gh`, and a
#                                               registry login if the image is not public)
#   scripts/rescan-released.sh scan DIR         scan those archives; needs no registry and no token, so that none need
#                                               be there while the scanners run
set -euo pipefail
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
root="$(dirname "$here")"

pins() {
  local out status=0
  out="$(python3 "$here/update-image-digests.py" --dry-run 2>&1)" || status=$?
  printf '%s\n' "$out"
  if [ "$status" -ne 0 ] || grep -q "failed to query" <<<"$out"; then
    echo "::error::A registry query failed, so the pins are not known to be current."
    exit 1
  fi
  if ! grep -Eq "^all [1-9][0-9]* pinned image reference\(s\) match upstream digests$" <<<"$out"; then
    echo "::error::Pinned images are behind upstream (or none was checked). Update them: scripts/update-image-digests.py --apply"
    exit 1
  fi
}

# The highest version released that is no pre-release. The tag decides: release.yml marks no release as a pre-release,
# so GitHub's "latest" can be a release candidate.
released_tag() {
  local tags
  tags="$(gh release list --limit 1000 --exclude-drafts --exclude-pre-releases --json tagName --jq '.[].tagName')" || return 1
  grep -E '^v[0-9]+\.[0-9]+\.[0-9]+$' <<<"$tags" | sort -t. -k1.2,1n -k2,2n -k3,3n | tail -1
}

# The image that release says it published: its repository, at the digest in the release notes. A tag can move.
released_image() {
  local tag body line
  tag="$(released_tag)" || return 1
  body="$(gh release view "$tag" --json body --jq .body)" || return 1
  line="$(grep -E '^Container image: ' <<<"$body" || true)"
  # shellcheck disable=SC2016 # the backticks are the release note's own Markdown
  sed -nE 's/^Container image: `([^`]+):[^:`/]+` \(digest `(sha256:[0-9a-f]{64})`.*/\1@\2/p' <<<"$line"
}

fetch() {
  local dir=$1 ref="${2:-}" arch id got failed=0
  if [ -z "$ref" ]; then
    ref="$(released_image)" || ref=""
    [ -n "$ref" ] || { echo "::error::The latest release names no image digest, or cannot be read." >&2; exit 1; }
  fi
  echo "rescan: $ref"
  mkdir -p "$dir"
  for arch in amd64 arm64; do
    rm -f "$dir/service-$arch.oci.tar"
    id="$(podman pull --quiet --platform "linux/$arch" "$ref")" || { echo "::error::cannot pull linux/$arch of $ref" >&2; failed=1; continue; }
    # A single-architecture image is pulled whatever platform is asked for, and would be scanned twice and pass.
    got="$(podman image inspect --format '{{.Architecture}}' "$id")" || got=""
    [ "$got" = "$arch" ] || { echo "::error::$ref gave a '$got' image for linux/$arch" >&2; failed=1; continue; }
    podman save --format oci-archive -o "$dir/service-$arch.oci.tar" "$id"
  done
  return "$failed"
}

scan() {
  local dir=$1 arch failed=0
  for arch in amd64 arm64; do
    [ -f "$dir/service-$arch.oci.tar" ] || { echo "::error::no $arch image to scan" >&2; failed=1; continue; }
    python3 "$here/scan-vulnerabilities.py" image "oci-archive:$dir/service-$arch.oci.tar" \
      --expect-app-type rust-crate --config "$root/governance/vulnerability-exceptions.toml" || failed=1
  done
  return "$failed"
}

case "${1:-}" in
  pins) pins ;;
  fetch) fetch "${2:?a directory}" "${3:-}" ;;
  scan) scan "${2:?a directory}" ;;
  *) echo "usage: rescan-released.sh pins | fetch DIR [IMAGE] | scan DIR" >&2; exit 2 ;;
esac
