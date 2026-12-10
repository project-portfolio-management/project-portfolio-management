# The Compose stack's PostgreSQL, with TLS (spec §8.3a). The stack runs APP_ENV=production, where the service refuses
# a DB_URL without sslmode=require or stronger, so its database must offer TLS. This is the upstream image plus
# `openssl`, and an entrypoint that makes a self-signed certificate on first start. The service uses sslmode=require:
# the connection is encrypted, but the certificate is not checked, which is enough on the stack's own network and no
# more. A database elsewhere should have a certificate the service can verify (sslmode=verify-full).
#
# `ssl_groups`: PostgreSQL 19's own default (X25519:prime256v1, as in 18) does not offer the post-quantum hybrid, whatever its
# OpenSSL, so it is set here, hybrid first, the classical groups kept for older clients (spec PQC-4). The service's own
# database client offers the hybrid (PQC-3).
FROM docker.io/library/postgres:19-alpine@sha256:5486f5ec5895b1865a92723024e364ed90d09f3def5380251a0523df50608baa

RUN apk add --no-cache openssl

COPY --chmod=0755 tls-entrypoint.sh /usr/local/bin/tls-entrypoint.sh

ENTRYPOINT ["tls-entrypoint.sh"]
CMD ["postgres", \
     "-c", "ssl=on", \
     "-c", "ssl_cert_file=/var/lib/postgresql/tls/server.crt", \
     "-c", "ssl_key_file=/var/lib/postgresql/tls/server.key", \
     "-c", "ssl_min_protocol_version=TLSv1.3", \
     "-c", "ssl_groups=X25519MLKEM768:X25519:prime256v1"]
