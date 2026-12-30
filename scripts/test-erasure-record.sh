#!/bin/sh
# Self-test for scripts/write-erasure-record.sh (SA-11).
set -eu

REPO_ROOT="$(cd "$(dirname "$0")/.." && pwd)"
SCRIPT="$REPO_ROOT/scripts/write-erasure-record.sh"

tmp="$(mktemp -d)"
trap 'rm -rf -- "$tmp"' EXIT HUP INT TERM

hash_file() {
  if command -v sha256sum >/dev/null 2>&1; then
    sha256sum < "$1" | awk '{print $1}'
  else
    shasum -a 256 < "$1" | awk '{print $1}'
  fi
}

valid_sha="0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef"
rec="$tmp/erasure.md"
out="$(sh "$SCRIPT" \
  --out "$rec" \
  --deployment "acme-test" \
  --operator "Test Operator" \
  --authorization "CHG-1" \
  --volumes "postgres-data, ppm-artifacts removed" \
  --backups "all local and off-host backups deleted" \
  --keys "backup.pass and .env destroyed" \
  --export-sha256 "$valid_sha")"

test -f "$rec"
grep -Fq "acme-test" "$rec"
grep -Fq "Test Operator" "$rec"
grep -Fq "CHG-1" "$rec"
grep -Fq "postgres-data, ppm-artifacts removed" "$rec"
grep -Fq "backup.pass and .env destroyed" "$rec"
grep -Fq "$valid_sha" "$rec"

# Must print a 64-hex SHA-256 matching the written file.
printed="$(printf '%s' "$out" | awk '{print $1}')"
actual="$(hash_file "$rec")"
[ "$printed" = "$actual" ] || { printf 'digest mismatch: %s vs %s\n' "$printed" "$actual" >&2; exit 1; }

# Must enforce 0600 permissions (GNU stat -c first so GNU stat -f doesn't emit filesystem info).
mode="$(stat -c '%a' "$rec" 2>/dev/null || stat -f '%Lp' "$rec")"
[ "$mode" = "600" ] || { printf 'expected mode 600, got %s\n' "$mode" >&2; exit 1; }

# Must refuse to overwrite an existing record and leave its content unchanged.
if sh "$SCRIPT" \
  --out "$rec" \
  --deployment "other" \
  --operator "Other" \
  --authorization "CHG-2" \
  --volumes "v" \
  --backups "b" \
  --keys "k" 2>/dev/null; then
  printf 'expected refusal when overwriting existing record\n' >&2
  exit 1
fi
after="$(hash_file "$rec")"
[ "$after" = "$actual" ] || { printf 'existing record was modified on refused overwrite\n' >&2; exit 1; }

# Must refuse a dangling symlink and never create its target.
dangling_target="$tmp/should-not-exist.md"
dangling_link="$tmp/dangling.md"
ln -s "$dangling_target" "$dangling_link"
if sh "$SCRIPT" \
  --out "$dangling_link" \
  --deployment "acme-test" \
  --operator "Test Operator" \
  --authorization "CHG-1" \
  --volumes "v" \
  --backups "b" \
  --keys "k" 2>/dev/null; then
  printf 'expected refusal on dangling symlink\n' >&2
  exit 1
fi
[ ! -e "$dangling_target" ] || { printf 'dangling symlink target was created\n' >&2; exit 1; }

# Must refuse missing required fields.
if sh "$SCRIPT" --out "$tmp/missing.md" --deployment "acme-test" 2>/dev/null; then
  printf 'expected refusal when required fields are omitted\n' >&2
  exit 1
fi

# Must refuse whitespace-only required values.
if sh "$SCRIPT" \
  --out "$tmp/blank.md" \
  --deployment "   " \
  --operator "Test Operator" \
  --authorization "CHG-1" \
  --volumes "v" \
  --backups "b" \
  --keys "k" 2>/dev/null; then
  printf 'expected refusal for blank deployment\n' >&2
  exit 1
fi

# Must refuse invalid --export-sha256.
if sh "$SCRIPT" \
  --out "$tmp/badsha.md" \
  --deployment "acme-test" \
  --operator "Test Operator" \
  --authorization "CHG-1" \
  --volumes "v" \
  --backups "b" \
  --keys "k" \
  --export-sha256 "not-a-sha256" 2>/dev/null; then
  printf 'expected refusal for invalid --export-sha256\n' >&2
  exit 1
fi

# Must refuse embedded newlines in metadata fields.
nl_operator="$(printf 'Jane\nDoe')"
if sh "$SCRIPT" \
  --out "$tmp/newline.md" \
  --deployment "acme-test" \
  --operator "$nl_operator" \
  --authorization "CHG-1" \
  --volumes "v" \
  --backups "b" \
  --keys "k" 2>/dev/null; then
  printf 'expected refusal for embedded newline\n' >&2
  exit 1
fi

# Must refuse missing parent directory.
if sh "$SCRIPT" \
  --out "$tmp/no-such-dir/rec.md" \
  --deployment "acme-test" \
  --operator "Test Operator" \
  --authorization "CHG-1" \
  --volumes "v" \
  --backups "b" \
  --keys "k" 2>/dev/null; then
  printf 'expected refusal for missing parent directory\n' >&2
  exit 1
fi

# Must exit 2 cleanly on trailing flag without value and on unknown options.
rc=0
sh "$SCRIPT" --out "$tmp/trail.md" --keys 2>/dev/null || rc=$?
[ "$rc" -eq 2 ] || { printf 'expected exit 2 for trailing flag without value, got %s\n' "$rc" >&2; exit 1; }

rc=0
sh "$SCRIPT" --unknown-flag foo 2>/dev/null || rc=$?
[ "$rc" -eq 2 ] || { printf 'expected exit 2 for unknown flag, got %s\n' "$rc" >&2; exit 1; }

# Must leave no temporary files behind.
leftover="$(find "$tmp" -name '.erasure-record.tmp.*')"
[ -z "$leftover" ] || { printf 'leftover temp files: %s\n' "$leftover" >&2; exit 1; }

printf 'test-erasure-record: all checks passed\n'
