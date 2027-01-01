#!/usr/bin/env bash
# Tests for scripts/rescan-released.sh, with stand-ins for gh, podman and python3. Usage: bash scripts/test-rescan-released.sh
set -euo pipefail
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
tmp="$(mktemp -d "${TMPDIR:-/tmp}/ppm-rescan-test.XXXXXX")"
trap 'rm -rf "$tmp"' EXIT
digest="sha256:$(printf 'a%.0s' $(seq 64))"
export LOG="$tmp/log"

cat > "$tmp/gh" <<'FAKE'
#!/usr/bin/env bash
echo "gh $*" >> "$LOG"
case "$1 $2" in
  "release list") printf '%s\n' "$RELEASE_TAGS" ;;
  "release view") printf '%s\n' "$RELEASE_BODY" ;;
esac
exit "${GH_STATUS:-0}"
FAKE
# `save` writes the archive it is asked for; the architecture of an image is the one it was pulled for, unless ONLY_ARCH
# says the reference holds a single one.
cat > "$tmp/podman" <<'FAKE'
#!/usr/bin/env bash
echo "podman $*" >> "$LOG"
case "$1" in
  pull)
    for a in "$@"; do case "$a" in linux/*) echo "id-${a#linux/}" ;; esac; done ;;
  image)
    id="${!#}"
    echo "${ONLY_ARCH:-${id#id-}}" ;;
  save) while [ "$#" -gt 0 ]; do [ "$1" != "-o" ] || : > "$2"; shift; done ;;
esac
exit "${PODMAN_STATUS:-0}"
FAKE
cat > "$tmp/python3" <<'FAKE'
#!/usr/bin/env bash
echo "python3 $*" >> "$LOG"
case "$1" in
  *update-image-digests.py) printf '%s\n' "$PINS_OUTPUT"; exit "${PINS_STATUS:-0}" ;;
  *) case "$*" in *"$SCAN_FAILS"*) exit 1 ;; esac ;;
esac
FAKE
chmod +x "$tmp/gh" "$tmp/podman" "$tmp/python3"

expect() { # expected exit, what is tested, then the arguments of the script
  local want=$1 what=$2 got=0
  shift 2
  : > "$LOG"
  PATH="$tmp:$PATH" bash "$here/rescan-released.sh" "$@" > "$tmp/out" 2>&1 || got=$?
  [ "$got" -eq "$want" ] || { cat "$tmp/out" >&2; echo "FAIL: $what: exit $got, expected $want" >&2; exit 1; }
}

export PINS_OUTPUT="all 12 pinned image reference(s) match upstream digests"
expect 0 "current pins" pins
export PINS_OUTPUT="UPDATE ci.yml: registry.example.test/x:stable sha256:1 -> sha256:2
1 digest update(s) available (re-run with --apply to write them)"
expect 1 "an outdated pin fails" pins
export PINS_OUTPUT="WARN: failed to query registry.example.test/x:1: refused
all 12 pinned image reference(s) match upstream digests"
expect 1 "a failed query fails, though the script says all match and exits 0" pins
export PINS_OUTPUT="ERROR: failed to query registry.example.test/x:1: refused"
PINS_STATUS=1 expect 1 "a failed query that the script itself fails on" pins
export PINS_OUTPUT="all 0 pinned image reference(s) match upstream digests"
expect 1 "no pin found is not current" pins
export PINS_OUTPUT=""
expect 1 "no verdict is not current" pins

export SCAN_FAILS="nothing-fails"
export RELEASE_TAGS="v0.9.1
v0.11.0-rc.1
v0.10.0
v0.9.9"
export RELEASE_BODY="notes
Container image: \`registry.example.test/o/r:9.9.9\` (digest \`$digest\`; multi-arch OCI archives attached)"
got="$tmp/released"
expect 0 "the latest release is pulled" fetch "$got" ""
grep -q "^gh release view v0.10.0 " "$LOG" || { cat "$LOG" >&2; echo "FAIL: not the highest version that is no pre-release" >&2; exit 1; }
for arch in amd64 arm64; do
  grep -q "podman pull --quiet --platform linux/$arch registry.example.test/o/r@$digest\$" "$LOG" || { cat "$LOG" >&2; echo "FAIL: $arch is not pulled by digest" >&2; exit 1; }
  [ -f "$got/service-$arch.oci.tar" ] || { echo "FAIL: no archive for $arch" >&2; exit 1; }
done
! grep -q "scan-vulnerabilities" "$LOG" || { echo "FAIL: fetch scans, while the registry login is still there" >&2; exit 1; }
expect 0 "both archives are scanned" scan "$got"
[ "$(grep -c "scan-vulnerabilities.py image oci-archive:" "$LOG")" -eq 2 ] || { echo "FAIL: not both architectures are scanned" >&2; exit 1; }
! grep -Eq "^(gh|podman) " "$LOG" || { echo "FAIL: the scan needs no registry and no token" >&2; exit 1; }
SCAN_FAILS="amd64" expect 1 "a finding fails" scan "$got"
grep -q "arm64.oci.tar" "$LOG" || { echo "FAIL: the second architecture is not scanned after a finding" >&2; exit 1; }
rm "$got/service-arm64.oci.tar"
expect 1 "a missing archive fails" scan "$got"
grep -q "amd64.oci.tar" "$LOG" || { echo "FAIL: the one archive there is not scanned" >&2; exit 1; }
rm -rf "$got"
ONLY_ARCH=amd64 expect 1 "a single-architecture image does not pass as both" fetch "$got" ""
[ ! -f "$got/service-arm64.oci.tar" ] || { echo "FAIL: the amd64 image is saved as arm64" >&2; exit 1; }
PODMAN_STATUS=1 expect 1 "an image that cannot be pulled fails" fetch "$got" ""
GH_STATUS=1 expect 1 "a release that cannot be read fails" fetch "$got" ""
RELEASE_TAGS="v1.0.0-rc.1" expect 1 "only pre-releases is no release" fetch "$got" ""
RELEASE_BODY="notes with no image line" expect 1 "a release that names no digest fails" fetch "$got" ""
expect 0 "a named image" fetch "$got" "registry.example.test/o/r@$digest"
! grep -q "^gh " "$LOG" || { echo "FAIL: a named image needs no release" >&2; exit 1; }
# The workflow logs out before anything is scanned.
workflow="$here/../.github/workflows/container-rescan.yml"
awk '/podman logout/ { out = NR } /rescan-released\.sh scan/ { scan = NR } END { exit !(out && scan && out < scan) }' "$workflow" \
  || { echo "FAIL: container-rescan.yml does not log out before it scans" >&2; exit 1; }
! grep -q 'podman logout.*||' "$workflow" || { echo "FAIL: a failed logout is passed over" >&2; exit 1; }
grep -q "steps.logout.outcome == 'success'" "$workflow" || { echo "FAIL: the scan does not wait for the logout" >&2; exit 1; }
# The script reads the line release.yml writes: a change to one needs the other.
grep -qF 'echo "Container image: \`${REGISTRY}/${REPO}:${VERSION}\` (digest \`${DIGEST}\`;' "$here/../.github/workflows/release.yml" \
  || { echo "FAIL: release.yml no longer writes the image line rescan-released.sh reads" >&2; exit 1; }
echo "rescan-released: all tests passed"
