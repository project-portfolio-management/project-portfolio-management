# Containerization with Podman

Use rootless Podman, a `Containerfile`, and Open Container Initiative (OCI)
images. Keep the project buildable, runnable, and verifiable without Docker
or Google accounts, software, registries, or hosted services.

Apply these rules to projects that use containers. Keep the same checks
available locally and in continuous integration (CI).

## Keep the supply chain independent

- Use Podman for builds and execution. Use Buildah when a scripted build
  needs finer control over the image filesystem.
- Use fully qualified image references. Pin external images by SHA-256 digest
  and record the human-readable version alongside each digest.
- Check every build stage, test service, CI helper, and deployment image.
  Include tool downloads, package mirrors, vulnerability databases, signing
  services, and identity providers in the dependency inventory.
- Keep build and release commands in the repository so another CI provider
  can run them. Document how to replace each external service.
- For public projects, let contributors build and test without registry
  credentials. Restrict publishing to authorized maintainers or release jobs.
- If an upstream dependency requires Docker or Google, flag it and document
  a workable alternative. A mirror alone cannot establish independence if
  rebuilding the mirror still requires the original service.

## Choose the smallest practical runtime

- For a fully static executable, start with `FROM scratch`. Check the binary's
  actual linkage. Include any required CA certificates, time zone data,
  user records, and application resources.
- For a dynamically linked executable, include its loader, shared libraries,
  and required data. For interpreted applications, also include the runtime
  and locked production dependencies.
- When a shared base is useful, build a minimal filesystem from a supported
  distribution's signed packages. One option is Debian's `mmdebstrap` with
  an explicit package list and a verified Debian mirror.
- Keep shared base recipes, package versions, tests, and rebuild instructions
  under version control. Assign responsibility for security updates.
- Use separate build and runtime stages. Leave compilers, package managers,
  shells, and debugging tools out of the runtime unless the application
  requires them. Use an executable-form entrypoint that works without a shell.

## Limit privileges

- Run the application as a non-root user with an explicit UID and GID.
  Rootless Podman and the user inside the container are separate controls.
- Start with a read-only root filesystem, drop all Linux capabilities, and
  enable `no-new-privileges`. Provide only the writable paths the application
  needs. Use temporary storage for scratch files and volumes for durable data.
- Limit network access, exposed ports, CPU, memory, and process counts.
  Bind local development ports to loopback by default.
- Keep secrets out of the build context, image layers, build arguments, and
  logs. Use secret mounts. Avoid privileged mode and host engine sockets.
- Document and test any permissions the workload needs beyond these defaults.

## Verify and publish

- Test the final image on each supported architecture with the intended
  runtime restrictions. Check startup, readiness, normal operation, and
  graceful shutdown. Exercise DNS, TLS, and persistent storage where used.
- Scan operating-system packages and application dependencies, including
  libraries compiled into static binaries. Check scanner coverage before
  interpreting a report with zero findings.
- Block releases with fixable high or critical findings or known exploited
  vulnerabilities. Review remaining high and critical findings. Record the
  reason, owner, mitigation, and expiry for any exception.
- Generate a software bill of materials (SBOM) and build provenance for
  each release. Sign the image digest with independently controlled keys.
  Verify the digest, signer, and provenance before deployment.
- Publish to a replaceable OCI registry. A self-hosted registry such as zot
  can serve as the primary source. Keep portable OCI archives and the
  verification material needed to restore or migrate a release.
- Automate digest update proposals, rebuilds, and tests. Rescan released
  images regularly, even when application code has not changed.

## Which images a release ships (AG-19)

The service is the only image distributed through the registry and the portable release archives. The web UI is
an optional Compose profile built from the same Git tag as the service. Keeping that build with the checkout
lets operators use the matching client and API together without a second registry dependency. Only the service
has a published image selector (`PPM_SERVICE_IMAGE`).

The [release workflow](../../.github/workflows/release.yml) checks the UI package version against the tag,
builds and smoke-tests the UI alongside the service and includes the UI dependency SBOM. It publishes no UI
image or UI image attestation. The service digest and its provenance cover only the service. Operators using
the UI must [rebuild it on upgrade and rollback](../../operations/upgrade-and-migration.md#how-versions-and-migrations-work),
even when pulling the service.

## Test independence

1. On a clean runner, block access to Docker and Google services. Build and
   test with Podman using only the documented sources and credentials.
2. Cache the pinned inputs, including build tools and package dependencies.
   Repeat the build with external network access disabled.
3. Transfer the OCI archive and verification material to another host.
   Verify the release against a separately trusted public key, load the
   image, and run the smoke tests without pulling from a registry.
4. Record which checks passed, which were skipped, and any remaining
   provider dependencies.
