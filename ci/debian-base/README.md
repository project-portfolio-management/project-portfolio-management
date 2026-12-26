# Shared Minimal Debian 13 Base Image (`ci/debian-base`)

Version-controlled recipe for the minimal Debian 13 (`trixie`) base image used to build the service, UI, PostgreSQL 19,
Redis 8, and Fluvio CLI support images without relying on Docker Hub (`docker.io`).

## Contents

- [`packages.txt`](packages.txt): explicit list of installed Debian packages (`apt`, `ca-certificates`,
  `debian-archive-keyring`, `gpgv`, `tzdata`).
- [`build.sh`](build.sh): builds `localhost/ppm-debian-base:local` directly from signed Debian packages with
  `mmdebstrap` + Buildah (or Podman) on Linux hosts, or via [`Containerfile`](Containerfile) inside Podman on macOS
  and bootstrap hosts.
- [`Containerfile`](Containerfile): two-stage bootstrap (`registry.fedoraproject.org/fedora:43` pinned by digest ->
  `debootstrap` verified with `/usr/share/keyrings/debian-archive-keyring.gpg` -> `FROM scratch`). Fedora 43 ships
  `debootstrap` rather than `mmdebstrap`; Linux hosts with `mmdebstrap` use it directly in `build.sh`.
- [`test.sh`](test.sh): verifies the image under `--read-only --cap-drop=ALL --security-opt=no-new-privileges --user 65534:65534`
  (trixie release, CA bundle, UTC zoneinfo, Debian archive keyring, and absence of compilers/curl/node).

## Rebuild and verify

```sh
ci/debian-base/build.sh --manifest-out /tmp/debian-base-packages.tsv
ci/debian-base/test.sh localhost/ppm-debian-base:local
```

## Mirror verification and override

By default packages are fetched from `https://deb.debian.org/debian` and security updates from
`https://security.debian.org/debian-security`, verified by `mmdebstrap` against Debian's archive keyring
(`/usr/share/keyrings/debian-archive-keyring.gpg`). To use an internal signed mirror or local snapshot:

```sh
DEBIAN_MIRROR=https://mirror.example.org/debian \
DEBIAN_SECURITY_MIRROR=https://mirror.example.org/debian-security \
  ci/debian-base/build.sh
```

## Security updates and ownership

- **Owner:** the maintainer role ([`MAINTAINERS.md`](../../MAINTAINERS.md)).
- **Cadence:** `.github/workflows/container-rescan.yml` rescans released images weekly and checks upstream bootstrap
  digests (`scripts/update-image-digests.py --dry-run`). Security updates to Debian packages are picked up by
  rebuilding `ci/debian-base/build.sh` and re-releasing affected images.
- **Note:** production runtime stages for the service and UI end in `FROM scratch` and contain only the compiled
  binary or Node executable, exact `ldd`-resolved shared libraries, CA bundle, timezone data, minimal user records,
  and sliced `/var/lib/dpkg/status` metadata — no shell, `apt`, or `dpkg`.
