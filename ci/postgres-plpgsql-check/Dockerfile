# A test-only PostgreSQL 19 with the `plpgsql_check` extension (RE-28, spec §8.3 "functions are checked"). CI's `api-db` job
# migrates a throwaway database on this image and runs scripts/check-plpgsql.sh over every PL/pgSQL function. It is never
# deployed: the Compose stack's database is ci/postgres-tls, which has no extension.
#
# The extension is built from a source tarball whose SHA-256 is pinned here, with the LLVM bitcode step off (`with_llvm=no`,
# which the official Alpine image would otherwise need clang and llvm-dev for, and which a checker has no use for). Every
# build step is its own command under `set -e`, and the last line proves the extension was installed: a chain of `&&` hid a
# failed build in the first attempt (2 December 2026).
FROM docker.io/library/postgres:19-alpine@sha256:5486f5ec5895b1865a92723024e364ed90d09f3def5380251a0523df50608baa

ARG PLPGSQL_CHECK_VERSION=2.12.1
ARG PLPGSQL_CHECK_SHA256=da676f4d95bb1ce6e18e82256337b36e58e130fa10a37dfe5343dbd33c5ba430

RUN set -eux; \
    apk add --no-cache --virtual .build-deps build-base curl; \
    curl -fsSL -o /tmp/pc.tgz "https://github.com/okbob/plpgsql_check/archive/refs/tags/v${PLPGSQL_CHECK_VERSION}.tar.gz"; \
    echo "${PLPGSQL_CHECK_SHA256}  /tmp/pc.tgz" | sha256sum -c -; \
    mkdir /tmp/pc; \
    tar -xzf /tmp/pc.tgz -C /tmp/pc --strip-components=1; \
    cd /tmp/pc; \
    make USE_PGXS=1 with_llvm=no; \
    make USE_PGXS=1 with_llvm=no install; \
    cd /; \
    rm -rf /tmp/pc /tmp/pc.tgz; \
    apk del .build-deps; \
    test -f /usr/local/share/postgresql/extension/plpgsql_check.control
