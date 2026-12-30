#!/bin/sh
# Measure what TLS version and key-exchange group each hop agrees, and check for X25519MLKEM768 (PQC-5, PQC-8).
#
# Usage:
#   scripts/check-tls-group.sh host:port [starttls-protocol]
#   scripts/check-tls-group.sh --audit HOPS_FILE [--prom-out PATH]
#
# Single-hop examples:
#   scripts/check-tls-group.sh proxy.example.org:443              reverse proxy, IdP, webhook, Fluvio TLS, Redis TLS
#   scripts/check-tls-group.sh db.example.org:5432 postgres       PostgreSQL STARTTLS
#   scripts/check-tls-group.sh mail.example.org:587 smtp          SMTP STARTTLS
#
# HOPS_FILE format (one hop per line; `#` comments and blank lines ignored):
#   host:port [tls|postgres|smtp|imap|...]
#
# Exit 0: every checked hop agreed X25519MLKEM768.
# Exit 1: at least one hop did not agree X25519MLKEM768 (the negotiated version and group are printed).
# Exit 2: usage error, missing/invalid file, invalid protocol, or OPENSSL is older than 3.5.
set -eu

openssl_bin="${OPENSSL:-openssl}"
audit_file=""
prom_out=""

usage() {
  cat <<'EOF'
Measure what TLS version and key-exchange group each hop agrees, and check for X25519MLKEM768 (PQC-5, PQC-8).

Usage:
  scripts/check-tls-group.sh host:port [starttls-protocol]
  scripts/check-tls-group.sh --audit HOPS_FILE [--prom-out PATH]

Single-hop examples:
  scripts/check-tls-group.sh proxy.example.org:443              reverse proxy, IdP, webhook, Fluvio TLS, Redis TLS
  scripts/check-tls-group.sh db.example.org:5432 postgres       PostgreSQL STARTTLS
  scripts/check-tls-group.sh mail.example.org:587 smtp          SMTP STARTTLS

HOPS_FILE format (one hop per line; `#` comments and blank lines ignored):
  host:port [tls|postgres|smtp|imap|...]

Exit 0: every checked hop agreed X25519MLKEM768.
Exit 1: at least one hop did not agree X25519MLKEM768 (the negotiated version and group are printed).
Exit 2: usage error, missing/invalid file, invalid protocol, or OPENSSL is older than 3.5.
EOF
}

require_openssl_pqc() {
  if ! "$openssl_bin" list -tls-groups 2>/dev/null | grep -q X25519MLKEM768; then
    printf 'check-tls-group: %s has no X25519MLKEM768; set OPENSSL to 3.5 or later\n' "$("$openssl_bin" version)" >&2
    exit 2
  fi
}

validate_proto() {
  case "$1" in
    tls|postgres|smtp|imap|pop3|ftp|xmpp|xmpp-server|irc|lmtp|mysql|sieve|ldap)
      return 0
      ;;
    *)
      printf 'check-tls-group: unsupported STARTTLS protocol: %s\n' "$1" >&2
      exit 2
      ;;
  esac
}

escape_prom_label() {
  printf '%s\n' "$1" \
    | tr -d '\r' \
    | sed 's/\\/\\\\/g; s/"/\\"/g' \
    | awk 'NR > 1 { printf "\\n" } { printf "%s", $0 }'
}

# Sets globals: LAST_VERSION, LAST_GROUP, LAST_HYBRID (1 or 0)
probe_hop() {
  hop="$1"
  proto="${2:-tls}"
  validate_proto "$proto"

  # Offer hybrid first plus classical fallbacks so we measure what the peer actually agrees.
  if [ "$proto" = "tls" ]; then
    out="$("$openssl_bin" s_client -connect "$hop" -groups X25519MLKEM768:X25519:P-256:P-384 </dev/null 2>&1)" || true
  else
    out="$("$openssl_bin" s_client -connect "$hop" -starttls "$proto" -groups X25519MLKEM768:X25519:P-256:P-384 </dev/null 2>&1)" || true
  fi

  # Detect failed handshakes where OpenSSL still prints SSL-Session Protocol : TLSv1.3 with Cipher : 0000.
  if printf '%s\n' "$out" | grep -Eq '^New,[[:space:]]*\(NONE\)|^[[:space:]]*Cipher[[:space:]]*:[[:space:]]*0000([[:space:]]|$)'; then
    LAST_VERSION="unknown"
    LAST_GROUP="unknown"
  else
    LAST_VERSION="$(printf '%s\n' "$out" | sed -n 's/^New,[[:space:]]*\(TLSv[^,]*\),.*$/\1/p' | head -n 1)"
    if [ -z "$LAST_VERSION" ]; then
      LAST_VERSION="$(printf '%s\n' "$out" | sed -n 's/^[[:space:]]*Protocol[[:space:]]*:[[:space:]]*\(TLSv[^[:space:]]*\).*$/\1/p' | head -n 1)"
    fi
    [ -n "$LAST_VERSION" ] || LAST_VERSION="unknown"

    # First pass: TLS 1.3 Negotiated group (must take priority over Peer Temp Key printed earlier in OpenSSL 3.5+).
    LAST_GROUP="$(printf '%s\n' "$out" | sed -n 's/^Negotiated TLS1\.3 group:[[:space:]]*\([^[:space:]]*\).*$/\1/p' | head -n 1)"
    # Second pass: TLS 1.2 / fallback Server/Peer Temp Key (`ECDH, prime256v1, 256 bits` -> `prime256v1`, `X25519, 253 bits` -> `X25519`).
    if [ -z "$LAST_GROUP" ]; then
      LAST_GROUP="$(printf '%s\n' "$out" | sed -n \
        -e 's/^Server Temp Key:[[:space:]]*ECDH,[[:space:]]*\([^,[:space:]]*\).*$/\1/p' \
        -e 's/^Peer Temp Key:[[:space:]]*ECDH,[[:space:]]*\([^,[:space:]]*\).*$/\1/p' | head -n 1)"
    fi
    if [ -z "$LAST_GROUP" ]; then
      LAST_GROUP="$(printf '%s\n' "$out" | sed -n \
        -e 's/^Server Temp Key:[[:space:]]*\([^,[:space:]]*\).*$/\1/p' \
        -e 's/^Peer Temp Key:[[:space:]]*\([^,[:space:]]*\).*$/\1/p' | head -n 1)"
    fi
    [ -n "$LAST_GROUP" ] || LAST_GROUP="unknown"
  fi

  if [ "$LAST_GROUP" = "X25519MLKEM768" ]; then
    LAST_HYBRID=1
    printf '%s (%s): %s group=%s\n' "$hop" "$proto" "$LAST_VERSION" "$LAST_GROUP"
    return 0
  else
    LAST_HYBRID=0
    printf '%s (%s): %s group=%s (the hybrid was NOT agreed)\n' "$hop" "$proto" "$LAST_VERSION" "$LAST_GROUP" >&2
    return 1
  fi
}

case "${1:-}" in
  "")
    usage >&2
    exit 2
    ;;
  -h|--help)
    usage
    exit 0
    ;;
  --audit)
    shift
    if [ "$#" -lt 1 ]; then
      usage >&2
      exit 2
    fi
    audit_file="$1"
    shift
    while [ "$#" -gt 0 ]; do
      case "$1" in
        --prom-out)
          if [ "$#" -lt 2 ]; then
            usage >&2
            exit 2
          fi
          prom_out="$2"
          shift 2
          ;;
        *)
          printf 'check-tls-group: unknown option: %s\n' "$1" >&2
          exit 2
          ;;
      esac
    done
    if [ ! -r "$audit_file" ] || [ -d "$audit_file" ]; then
      printf 'check-tls-group: cannot read %s\n' "$audit_file" >&2
      exit 2
    fi
    if [ -n "$prom_out" ] && [ -d "$prom_out" ]; then
      printf 'check-tls-group: --prom-out cannot be a directory: %s\n' "$prom_out" >&2
      exit 2
    fi
    require_openssl_pqc
    prom_tmp=""
    if [ -n "$prom_out" ]; then
      prom_dir="$(dirname -- "$prom_out")"
      case "$prom_dir" in
        -*) prom_dir="./$prom_dir" ;;
      esac
      case "$prom_out" in
        -*) prom_out_path="./$prom_out" ;;
        *) prom_out_path="$prom_out" ;;
      esac
      if [ ! -d "$prom_dir" ]; then
        printf 'check-tls-group: output directory does not exist: %s\n' "$prom_dir" >&2
        exit 2
      fi
      prom_tmp="$(mktemp "$prom_dir/.ppm-tls-hops.tmp.XXXXXX")"
      trap 'rm -f -- "$prom_tmp"' EXIT INT TERM HUP
      {
        printf '# HELP ppm_tls_hop_hybrid_agreed Whether the hop agreed X25519MLKEM768 (1=yes, 0=no).\n'
        printf '# TYPE ppm_tls_hop_hybrid_agreed gauge\n'
      } > "$prom_tmp"
    fi
    seen_keys="
"
    checked=0
    failed=0
    while IFS= read -r raw || [ -n "$raw" ]; do
      line="$(printf '%s\n' "$raw" | tr -d '\r' | sed 's/#.*$//; s/^[[:space:]]*//; s/[[:space:]]*$//')"
      [ -n "$line" ] || continue
      # Parse without pathname expansion (preserves IPv6 [::1]:443 and rejects extra tokens).
      set -f
      # shellcheck disable=SC2086
      set -- $line
      set +f
      if [ "$#" -gt 2 ]; then
        printf 'check-tls-group: unexpected extra token on audit line: %s\n' "$line" >&2
        exit 2
      fi
      hop="$1"
      proto="${2:-tls}"
      validate_proto "$proto"
      pair_key="${hop}|${proto}"
      case "$seen_keys" in
        *"
${pair_key}
"*)
          printf 'check-tls-group: duplicate hop in %s: %s (%s)\n' "$audit_file" "$hop" "$proto" >&2
          exit 2
          ;;
      esac
      seen_keys="${seen_keys}${pair_key}
"
      checked=$((checked + 1))
      if ! probe_hop "$hop" "$proto"; then
        failed=$((failed + 1))
      fi
      if [ -n "$prom_tmp" ]; then
        ehop="$(escape_prom_label "$hop")"
        eproto="$(escape_prom_label "$proto")"
        ever="$(escape_prom_label "$LAST_VERSION")"
        egrp="$(escape_prom_label "$LAST_GROUP")"
        printf 'ppm_tls_hop_hybrid_agreed{hop="%s",protocol="%s",tls_version="%s",group="%s"} %s\n' \
          "$ehop" "$eproto" "$ever" "$egrp" "$LAST_HYBRID" >> "$prom_tmp"
      fi
    done < "$audit_file"
    if [ "$checked" -eq 0 ]; then
      printf 'check-tls-group: no hops listed in %s\n' "$audit_file" >&2
      exit 2
    fi
    if [ -n "$prom_tmp" ]; then
      now_ts="$(date -u '+%s')"
      {
        printf '# HELP ppm_tls_hop_checked_timestamp_seconds Unix timestamp of the last per-hop TLS group check.\n'
        printf '# TYPE ppm_tls_hop_checked_timestamp_seconds gauge\n'
        printf 'ppm_tls_hop_checked_timestamp_seconds %s\n' "$now_ts"
      } >> "$prom_tmp"
      chmod 0644 "$prom_tmp"
      mv -f "$prom_tmp" "$prom_out_path"
    fi
    [ "$failed" -eq 0 ]
    ;;
  -*)
    printf 'check-tls-group: unknown option: %s\n' "$1" >&2
    exit 2
    ;;
  *)
    if [ "$#" -gt 2 ]; then
      printf 'check-tls-group: unexpected extra argument: %s\n' "$3" >&2
      exit 2
    fi
    validate_proto "${2:-tls}"
    require_openssl_pqc
    probe_hop "$1" "${2:-tls}"
    ;;
esac
