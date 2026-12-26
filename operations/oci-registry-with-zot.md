# Self-Hosted OCI Registry with zot

`release.yml` publishes to `ghcr.io` by default, but nothing in the project depends on GitHub Container Registry. Any
OCI Distribution v2 registry works; **zot** is a minimal, Apache-2.0-licensed, OCI-native registry suitable as a
primary registry or an internal mirror.

## 1. Run a local or internal zot registry (rootless Podman)

Create a minimal zot config (`zot-config.json`):

```json
{
  "distSpecVersion": "1.1.0",
  "storage": {
    "rootDirectory": "/var/lib/zot"
  },
  "http": {
    "address": "0.0.0.0",
    "port": "5000"
  },
  "log": {
    "level": "info"
  }
}
```

Run zot with rootless Podman (the host port mapping `-p 127.0.0.1:5000:5000` binds to loopback on the host; put a TLS 1.3 reverse proxy in front for shared access):

```sh
mkdir -m 700 -p /srv/zot-data
podman run -d --name ppm-zot \
  --read-only \
  --cap-drop=ALL \
  --security-opt=no-new-privileges \
  --user 1000:1000 \
  --tmpfs /tmp:rw,noexec,nosuid,nodev,size=32m \
  -p 127.0.0.1:5000:5000 \
  -v "$PWD/zot-config.json:/etc/zot/config.json:ro,Z" \
  -v /srv/zot-data:/var/lib/zot:Z \
  <zot-oci-image-pinned-by-digest> serve /etc/zot/config.json
```

(Mirror or build zot from source at `github.com/project-zot/zot` and pin it by `@sha256:` digest before deploying.)

## 2. Verify and migrate a portable OCI release archive

Every release attaches portable `.oci.tar` archives, `release-manifest-linux-<arch>.json`, `release-manifest-linux-<arch>.json.sig` (when
signed), `provenance-linux-<arch>.intoto.json`, `sbom-linux-<arch>.cdx.json`, and `SHA256SUMS-linux-<arch>`.

Verify the bundle against the separately trusted maintainer Ed25519 public key, then load and push to zot:

```sh
scripts/container-verify.sh \
  --bundle ./release-bundle-amd64 \
  --arch amd64 \
  --public-key /etc/ppm/release-signing-pub.pem \
  --load

# Push the verified OCI archive to zot (with skopeo or podman push):
skopeo copy \
  oci-archive:./release-bundle-amd64/project-portfolio-management-service-0.4.1-linux-amd64.oci.tar \
  docker://registry.example.org/ppm/project-portfolio-management:0.4.1
```

(Replace `registry.example.org` with your zot hostname.)

## 3. Deploy from zot

Set `PPM_SERVICE_IMAGE` in `.env` (pinned by digest!) and pull instead of building:

```sh
PPM_SERVICE_IMAGE=registry.example.org/ppm/project-portfolio-management@sha256:<manifest-digest>
podman compose pull api
podman compose build postgres redis
podman compose up -d --wait
```

## 4. Point the release workflow at zot

Set the repository variables/secrets (no workflow edit required):

- `OCI_REGISTRY`: `registry.example.org`
- `OCI_REGISTRY_TOKEN`: registry write token (maintainer/release job only)
- `PPM_RELEASE_SIGNING_KEY`: Ed25519 private key PEM for signing `release-manifest.json`
- `PPM_REQUIRE_RELEASE_SIGNATURE`: `1`
