#!/bin/sh
# Write a dated erasure record after destroying a deployment's volumes, backups, and keys (SA-11).
#
# Usage:
#   scripts/write-erasure-record.sh \
#     --out PATH \
#     --deployment NAME \
#     --operator NAME \
#     --authorization REF \
#     --volumes SUMMARY \
#     --backups SUMMARY \
#     --keys SUMMARY \
#     [--residual SUMMARY] \
#     [--export-sha256 HEX64]
#
# Refuses to overwrite an existing file or follow a symlink, writes atomically
# with mode 0600, and prints the record's SHA-256.
set -eu

out=""
deployment=""
operator=""
authorization=""
volumes=""
backups=""
keys=""
residual="None recorded"
export_sha256=""

usage() {
  cat <<'EOF'
Write a dated erasure record after destroying a deployment's volumes, backups, and keys (SA-11).

Usage:
  scripts/write-erasure-record.sh \
    --out PATH \
    --deployment NAME \
    --operator NAME \
    --authorization REF \
    --volumes SUMMARY \
    --backups SUMMARY \
    --keys SUMMARY \
    [--residual SUMMARY] \
    [--export-sha256 HEX64]

Refuses to overwrite an existing file or follow a symlink, writes atomically
with mode 0600, and prints the record's SHA-256.
EOF
}

while [ "$#" -gt 0 ]; do
  case "$1" in
    --out|--deployment|--operator|--authorization|--volumes|--backups|--keys|--residual|--export-sha256)
      flag="$1"
      if [ "$#" -lt 2 ]; then
        printf 'write-erasure-record: %s requires a value\n' "$flag" >&2
        exit 2
      fi
      val="$2"
      shift 2
      case "$flag" in
        --out) out="$val" ;;
        --deployment) deployment="$val" ;;
        --operator) operator="$val" ;;
        --authorization) authorization="$val" ;;
        --volumes) volumes="$val" ;;
        --backups) backups="$val" ;;
        --keys) keys="$val" ;;
        --residual) residual="$val" ;;
        --export-sha256) export_sha256="$val" ;;
      esac
      ;;
    -h|--help)
      usage
      exit 0
      ;;
    *)
      printf 'write-erasure-record: unknown option: %s\n' "$1" >&2
      exit 2
      ;;
  esac
done

reject_newlines() {
  label="$1"
  val="$2"
  case "$val" in
    *"
"*|*"$(printf '\r')"*)
      printf 'write-erasure-record: --%s must be a single line\n' "$label" >&2
      exit 2
      ;;
  esac
}

require_non_empty() {
  label="$1"
  val="$2"
  reject_newlines "$label" "$val"
  trimmed="$(printf '%s' "$val" | tr -d '[:space:]')"
  if [ -z "$trimmed" ]; then
    printf 'write-erasure-record: --%s is required and cannot be blank\n' "$label" >&2
    exit 2
  fi
}

require_non_empty "out" "$out"
require_non_empty "deployment" "$deployment"
require_non_empty "operator" "$operator"
require_non_empty "authorization" "$authorization"
require_non_empty "volumes" "$volumes"
require_non_empty "backups" "$backups"
require_non_empty "keys" "$keys"
require_non_empty "residual" "$residual"

if [ -n "$export_sha256" ]; then
  reject_newlines "export-sha256" "$export_sha256"
  if ! printf '%s\n' "$export_sha256" | grep -Eq '^[0-9a-fA-F]{64}$'; then
    printf 'write-erasure-record: --export-sha256 must be 64 hexadecimal characters\n' >&2
    exit 2
  fi
fi

if command -v sha256sum >/dev/null 2>&1; then
  hasher="sha256sum"
elif command -v shasum >/dev/null 2>&1; then
  hasher="shasum"
else
  printf 'write-erasure-record: neither sha256sum nor shasum is installed\n' >&2
  exit 2
fi

if [ -e "$out" ] || [ -L "$out" ]; then
  printf 'write-erasure-record: refusing to overwrite existing record or symlink: %s\n' "$out" >&2
  exit 1
fi

parent="$(dirname -- "$out")"
case "$parent" in
  -*) parent="./$parent" ;;
esac
case "$out" in
  -*) out_path="./$out" ;;
  *) out_path="$out" ;;
esac
if [ ! -d "$parent" ]; then
  printf 'write-erasure-record: output directory does not exist: %s\n' "$parent" >&2
  exit 1
fi

timestamp="$(date -u '+%Y-%m-%dT%H:%M:%SZ')"
umask 077
tmp="$(mktemp "$parent/.erasure-record.tmp.XXXXXX")"
trap 'rm -f -- "$tmp"' EXIT HUP INT TERM

{
  printf '# Deployment Erasure Record\n\n'
  printf -- '- **Deployment:** %s\n' "$deployment"
  printf -- '- **Recorded (UTC):** %s\n' "$timestamp"
  printf -- '- **Operator:** %s\n' "$operator"
  printf -- '- **Authorization:** %s\n' "$authorization"
  if [ -n "$export_sha256" ]; then
    printf -- '- **Final export SHA256SUMS digest:** `%s`\n' "$export_sha256"
  fi
  printf '\n## Destroyed assets\n\n'
  printf -- '- **Hosted volumes and runtime stores:** %s\n' "$volumes"
  printf -- '- **Backups (local and off-host):** %s\n' "$backups"
  printf -- '- **Backup encryption keys and deployment secrets:** %s\n' "$keys"
  printf '\n## Residual retention or exceptions\n\n'
  printf '%s\n' "$residual"
} > "$tmp"

chmod 600 "$tmp"

# Atomic create-only publish: ln refuses if $out_path already exists (or is a symlink).
if ! ln "$tmp" "$out_path" 2>/dev/null; then
  printf 'write-erasure-record: refusing to overwrite existing record: %s\n' "$out" >&2
  exit 1
fi
rm -f -- "$tmp"

if [ "$hasher" = "sha256sum" ]; then
  digest="$(sha256sum < "$out_path" | awk '{print $1}')"
else
  digest="$(shasum -a 256 < "$out_path" | awk '{print $1}')"
fi

printf '%s  %s\n' "$digest" "$out"
