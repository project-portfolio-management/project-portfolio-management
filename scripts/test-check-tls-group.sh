#!/bin/sh
# Unit tests for scripts/check-tls-group.sh using a stubbed OPENSSL binary (PQC-8).
set -eu

REPO_ROOT="$(cd "$(dirname "$0")/.." && pwd)"
SCRIPT="$REPO_ROOT/scripts/check-tls-group.sh"

tmp="$(mktemp -d)"
trap 'rm -rf -- "$tmp"' EXIT HUP INT TERM

# Stub OpenSSL 3.5+ that inspects -connect and -starttls to simulate different hops.
cat > "$tmp/fake-openssl" <<'EOF'
#!/bin/sh
if [ "$1" = "version" ]; then
  printf 'OpenSSL 3.5.0\n'
  exit 0
fi
if [ "$1" = "list" ]; then
  printf 'X25519MLKEM768\nX25519\n'
  exit 0
fi
if [ "$1" = "s_client" ]; then
  args="$*"
  case "$args" in
    *"proxy.example.org:443"*)
      # OpenSSL 3.5+ prints Peer Temp Key before Negotiated TLS1.3 group.
      printf 'New, TLSv1.3, Cipher is TLS_AES_256_GCM_SHA384\nPeer Temp Key: X25519MLKEM768, 1216 bits\nNegotiated TLS1.3 group: X25519MLKEM768\nProtocol  : TLSv1.3\n'
      ;;
    *"[::1]:443"*)
      printf 'New, TLSv1.3, Cipher is TLS_AES_256_GCM_SHA384\nNegotiated TLS1.3 group: X25519MLKEM768\n'
      ;;
    *"db.example.org:5432"*"-starttls postgres"*)
      printf 'New, TLSv1.3, Cipher is TLS_AES_256_GCM_SHA384\nNegotiated TLS1.3 group: X25519MLKEM768\n'
      ;;
    *"mail.example.org:587"*"-starttls smtp"*)
      printf 'New, TLSv1.3, Cipher is TLS_AES_256_GCM_SHA384\nPeer Temp Key: ECDH, prime256v1, 256 bits\nNegotiated TLS1.3 group: secp256r1\nProtocol  : TLSv1.3\n'
      ;;
    *"legacy.example.org:443"*)
      printf 'New, TLSv1.2, Cipher is ECDHE-RSA-AES256-GCM-SHA384\nServer Temp Key: ECDH, prime256v1, 256 bits\nProtocol  : TLSv1.2\n'
      ;;
    *"failed-hs.example.org:443"*)
      # Failed handshake where OpenSSL still prints SSL-Session Protocol : TLSv1.3 and Cipher : 0000.
      printf 'New, (NONE), Cipher is (NONE)\nSSL-Session:\n    Protocol  : TLSv1.3\n    Cipher    : 0000\n'
      exit 1
      ;;
    *)
      printf 'connect:errno=61\n'
      exit 1
      ;;
  esac
  exit 0
fi
exit 2
EOF
chmod +x "$tmp/fake-openssl"

# Stub old OpenSSL (< 3.5) without X25519MLKEM768.
cat > "$tmp/old-openssl" <<'EOF'
#!/bin/sh
if [ "$1" = "version" ]; then printf 'OpenSSL 3.0.15\n'; exit 0; fi
if [ "$1" = "list" ]; then printf 'X25519\n'; exit 0; fi
exit 1
EOF
chmod +x "$tmp/old-openssl"

# 1. Single hop agreeing hybrid -> exit 0 and reports group.
out="$(OPENSSL="$tmp/fake-openssl" sh "$SCRIPT" proxy.example.org:443)"
printf '%s\n' "$out" | grep -Fq 'TLSv1.3 group=X25519MLKEM768'

# 2. Stdin invocation (`sh -s -- ... < script`, as used by scripts/container-smoke.sh).
out="$(OPENSSL="$tmp/fake-openssl" sh -s -- db.example.org:5432 postgres < "$SCRIPT")"
printf '%s\n' "$out" | grep -Fq '(postgres): TLSv1.3 group=X25519MLKEM768'
sh -s -- --help < "$SCRIPT" | grep -Fq 'Usage:'

# 3. TLS 1.3 classical fallback where Peer Temp Key prints before Negotiated TLS1.3 group.
rc=0
err="$(OPENSSL="$tmp/fake-openssl" sh "$SCRIPT" mail.example.org:587 smtp 2>&1)" || rc=$?
[ "$rc" -eq 1 ] || { printf 'expected exit 1 for classical SMTP, got %s\n' "$rc" >&2; exit 1; }
printf '%s\n' "$err" | grep -Fq '(smtp): TLSv1.3 group=secp256r1'

# 4. Failed handshake must not be misreported as TLSv1.3.
rc=0
err="$(OPENSSL="$tmp/fake-openssl" sh "$SCRIPT" failed-hs.example.org:443 2>&1)" || rc=$?
[ "$rc" -eq 1 ] || { printf 'expected exit 1 for failed handshake, got %s\n' "$rc" >&2; exit 1; }
printf '%s\n' "$err" | grep -Fq 'unknown group=unknown'

# 5. Unreachable peer -> exit 1, unknown.
rc=0
err="$(OPENSSL="$tmp/fake-openssl" sh "$SCRIPT" unreachable.example.org:443 2>&1)" || rc=$?
[ "$rc" -eq 1 ] || { printf 'expected exit 1 for unreachable peer, got %s\n' "$rc" >&2; exit 1; }
printf '%s\n' "$err" | grep -Fq 'unknown group=unknown'

# 6. Old OpenSSL -> exit 2.
rc=0
OPENSSL="$tmp/old-openssl" sh "$SCRIPT" proxy.example.org:443 2>/dev/null || rc=$?
[ "$rc" -eq 2 ] || { printf 'expected exit 2 for old openssl, got %s\n' "$rc" >&2; exit 1; }

# 7. CLI validation: no args, unknown flag, extra arg, unsupported STARTTLS -> exit 2.
for bad_case in \
  "" \
  "--bogus" \
  "proxy.example.org:443 tls extra" \
  "proxy.example.org:443 bogusproto"; do
  rc=0
  if [ -z "$bad_case" ]; then
    OPENSSL="$tmp/fake-openssl" sh "$SCRIPT" 2>/dev/null || rc=$?
  else
    # shellcheck disable=SC2086
    OPENSSL="$tmp/fake-openssl" sh "$SCRIPT" $bad_case 2>/dev/null || rc=$?
  fi
  [ "$rc" -eq 2 ] || { printf 'expected exit 2 for args [%s], got %s\n' "$bad_case" "$rc" >&2; exit 1; }
done

# 8. Multi-hop audit + Prometheus textfile export (including IPv6 literal & CRLF).
printf '# Comment line\r\nproxy.example.org:443\r\n[::1]:443\r\ndb.example.org:5432 postgres\r\nmail.example.org:587 smtp\r\nlegacy.example.org:443\r\n' > "$tmp/hops.txt"

prom="$tmp/tls_hops.prom"
rc=0
OPENSSL="$tmp/fake-openssl" sh "$SCRIPT" --audit "$tmp/hops.txt" --prom-out "$prom" >/dev/null 2>&1 || rc=$?
[ "$rc" -eq 1 ] || { printf 'expected exit 1 for mixed audit, got %s\n' "$rc" >&2; exit 1; }
grep -Fq 'ppm_tls_hop_hybrid_agreed{hop="proxy.example.org:443",protocol="tls",tls_version="TLSv1.3",group="X25519MLKEM768"} 1' "$prom"
grep -Fq 'ppm_tls_hop_hybrid_agreed{hop="[::1]:443",protocol="tls",tls_version="TLSv1.3",group="X25519MLKEM768"} 1' "$prom"
grep -Fq 'ppm_tls_hop_hybrid_agreed{hop="db.example.org:5432",protocol="postgres",tls_version="TLSv1.3",group="X25519MLKEM768"} 1' "$prom"
grep -Fq 'ppm_tls_hop_hybrid_agreed{hop="mail.example.org:587",protocol="smtp",tls_version="TLSv1.3",group="secp256r1"} 0' "$prom"
grep -Fq 'ppm_tls_hop_hybrid_agreed{hop="legacy.example.org:443",protocol="tls",tls_version="TLSv1.2",group="prime256v1"} 0' "$prom"
grep -Eq '^ppm_tls_hop_checked_timestamp_seconds [0-9]+$' "$prom"

# 9. Label escaping for quotes and backslashes.
printf 'weird\\"hop:443\n' > "$tmp/escape.txt"
rc=0
OPENSSL="$tmp/fake-openssl" sh "$SCRIPT" --audit "$tmp/escape.txt" --prom-out "$tmp/escape.prom" >/dev/null 2>&1 || rc=$?
[ "$rc" -eq 1 ] || { printf 'expected exit 1 for unreachable escaped hop, got %s\n' "$rc" >&2; exit 1; }
grep -Fq 'hop="weird\\\"hop:443"' "$tmp/escape.prom"

# 10. Comments-only audit file & duplicate hop -> exit 2 and no prom file created.
printf '# only comments\n\n' > "$tmp/empty.txt"
rc=0
OPENSSL="$tmp/fake-openssl" sh "$SCRIPT" --audit "$tmp/empty.txt" --prom-out "$tmp/empty.prom" 2>/dev/null || rc=$?
[ "$rc" -eq 2 ] || { printf 'expected exit 2 for empty audit file, got %s\n' "$rc" >&2; exit 1; }
[ ! -e "$tmp/empty.prom" ] || { printf 'prom file should not be written for empty audit\n' >&2; exit 1; }

printf 'proxy.example.org:443\nproxy.example.org:443 tls\n' > "$tmp/dup.txt"
rc=0
OPENSSL="$tmp/fake-openssl" sh "$SCRIPT" --audit "$tmp/dup.txt" --prom-out "$tmp/dup.prom" >/dev/null 2>&1 || rc=$?
[ "$rc" -eq 2 ] || { printf 'expected exit 2 for duplicate hop, got %s\n' "$rc" >&2; exit 1; }
[ ! -e "$tmp/dup.prom" ] || { printf 'prom file should not be written on duplicate hop\n' >&2; exit 1; }

# 11. All-hybrid audit exits 0.
printf 'proxy.example.org:443\ndb.example.org:5432 postgres\n' > "$tmp/hops-ok.txt"
OPENSSL="$tmp/fake-openssl" sh "$SCRIPT" --audit "$tmp/hops-ok.txt" --prom-out "$tmp/ok.prom" >/dev/null

# 12. No leftover temporary files.
leftover="$(find "$tmp" -name '.ppm-tls-hops.tmp.*')"
[ -z "$leftover" ] || { printf 'leftover temp files: %s\n' "$leftover" >&2; exit 1; }

printf 'test-check-tls-group: all checks passed\n'
