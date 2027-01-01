# Release evidence (OA-5)

One entry per release, newest first: what was released, from which commit, what checked it, what it is for, and what is
still open. An assessor or a deployer reads it beside the release notes; it holds no secret and no private identifier.
Each entry is written by hand after the Release workflow ends, from `gh release view`, `gh run view` and the
registry; a field nobody has checked says so.

## Fields

| Field | What it holds |
| --- | --- |
| Version and commit | The tag, and the commit it names |
| Components | The service, matcher and web client versions in that commit; the mobile apps are outside the release tag (`spec/mobile-apps.md`) |
| Image | The registry (default `ghcr.io`, replaceable via `OCI_REGISTRY`), portable `.oci.tar` archives, and the multi-architecture manifest digest |
| Provenance | Whether the build-provenance attestation was made, and whether anyone verified it |
| CI | The CI run on the tagged commit, and the Release workflow run |
| Intended use | What the release is for and not for, in the words the specification uses |
| Open risks | Where the known open risks are recorded, and the ones that matter most for this release |
| Next review | When this entry, the accepted risks and the assurance documents are next read again, and by whom |

## v0.5.0

| Field | Evidence |
| --- | --- |
| Version and commit | `v0.5.0`, commit `6c9a0d3d127375804fc62fff4e5a7357629d2268`; published 2027-01-01 |
| Components | Service 0.5.0 (using domain 0.5.0, migration 0.2.2, datetime 0.2.0, matcher 0.3.1), web client 0.5.0, matcher 0.3.2. Published to crates.io: `project-portfolio-management 0.5.0`, `domain 0.5.0`, `migration 0.2.2`, `matcher 0.3.2`. Mobile apps remain outside the tag. |
| Image | `ghcr.io/project-portfolio-management/project-portfolio-management:0.5.0`, digest `sha256:06f12ce9f59955eb66f7892d7c321d5dd39930dd6e0563e6a504c3a8fcd21b09` as the [release notes](https://github.com/project-portfolio-management/project-portfolio-management/releases/tag/v0.5.0) report it (not independently pulled); 13 release assets. |
| CI | [Main CI](https://github.com/project-portfolio-management/project-portfolio-management/actions/runs/53198634041) and [Release](https://github.com/project-portfolio-management/project-portfolio-management/actions/runs/53203104688) succeeded on the tagged commit. [GitHub Pages](https://github.com/project-portfolio-management/project-portfolio-management.github.io/actions/runs/53206990731) deployed `6711608a`; the live site returned HTTP 200 with `0.5.0`. |
| Open risks | The iOS accessibility audit failed in the Mobile workflow on the tagged commit (outside the release tag); dependency review fails on pull requests (AU-154); see the 1 January 2027 handoff in `tasks.md`. No deployed environment was upgraded: the upgrade from 0.4.4 was not rehearsed on one. |

## v0.4.4

| Field | Value |
| --- | --- |
| Version and commit | `v0.4.4`, commit `38cd1aab9d9bc41766b4a28888f08097da875a01`; published 2026-12-27 (supersedes `v0.4.3`) |
| Components | Service 0.4.4 (using domain 0.4.1, migration 0.2.1, datetime 0.2.0, matcher 0.3.1), web client 0.4.4, matcher 0.3.1. Published and verified on crates.io: `project-portfolio-management 0.4.4`, `domain 0.4.1`, `migration 0.2.1`, `datetime 0.2.0`, `matcher 0.3.1`. Mobile apps remain outside the tag. |
| Image | `ghcr.io/project-portfolio-management/project-portfolio-management:0.4.4` at multi-arch digest `sha256:db3910d4fc7f8858ebcfa5ab385eb7c0ec30c41a7ebaad1c698fe7bea63b6a45`. 13 assets uploaded to [GitHub Release v0.4.4](https://github.com/project-portfolio-management/project-portfolio-management/releases/tag/v0.4.4) (both portable `.oci.tar` archives, `SHA256SUMS`, `release-manifest-*.json`, `provenance-*.intoto.json`, and CycloneDX SBOMs). |
| Provenance | Build provenance attestation succeeded and was uploaded to [GitHub attestations/87574375](https://github.com/project-portfolio-management/project-portfolio-management/attestations/87574375), Rekor transparency log ([logIndex 4603174110](https://search.sigstore.dev?logIndex=4603174110)), and GHCR referrer `sha256:f1f8dd899a209cd7c0e1de7ef5d3f1d4211afda845364b73ce0a36fd9a56cb0e`. Warnings: `PPM_RELEASE_SIGNING_KEY` is not configured (so OCI bundles are checksummed and carry provenance, but are unsigned), and GitHub's artifact-metadata storage record returned `no artifacts found` (check `artifact-metadata:write` permission). **Not verified locally:** `gh attestation verify` against the digest returned `remote registry authorization failed` without a local registry login. |
| CI | [Main CI](https://github.com/project-portfolio-management/project-portfolio-management/actions/runs/52154683429) succeeded on the tagged commit. [Release](https://github.com/project-portfolio-management/project-portfolio-management/actions/runs/52169752003) succeeded. [GitHub Pages](https://github.com/project-portfolio-management/project-portfolio-management.github.io/actions/runs/52154835630) deployed `aa8ef3a1`; live site returned HTTP 200 with `0.4.4`. |
| Intended use | As described under v0.2.2 below. |
| Open risks | As described under v0.4.1 below; `AU-213` and `AU-214` remain open. Production deployment, live SMTP delivery and signing key custody were not verified. |
| Next review | The project owner has not set a date. |

## v0.4.3

| Field | Value |
| --- | --- |
| Version and commit | `v0.4.3`, commit `40219b63c40d84264b0f33b873d47b22d5fe2c56`; tagged 2026-12-27 |
| Components | Service 0.4.3 (using domain 0.4.1 and matcher 0.3.1), web client 0.4.3, matcher 0.3.1. `domain 0.4.1` and `project-portfolio-management 0.4.3` were published to crates.io. Mobile apps remain outside the tag. |
| Image | `ghcr.io/project-portfolio-management/project-portfolio-management:0.4.3` pushed by Release run `52124882903` at multi-arch digest `sha256:4d3145012189de10859863c6cddf62f680f661849838f49ced6293fe8c2000fd`. **No GitHub Release was created for `v0.4.3`.** Superseded by `v0.4.4`. |
| Provenance | Build, smoke, scan, `cargo deny`, and CycloneDX SBOM jobs succeeded on both `linux/amd64` and `linux/arm64`. `Attest build provenance (GHCR)` failed because `podman login` did not write `$DOCKER_CONFIG/config.json` / `~/.docker/config.json`, halting the job before GitHub Release creation. |
| CI | [Main CI](https://github.com/project-portfolio-management/project-portfolio-management/actions/runs/52108657696) succeeded on the tagged commit. [Release](https://github.com/project-portfolio-management/project-portfolio-management/actions/runs/52124882903) failed at the attestation step (above). |
| Intended use | As described under v0.2.2 below. |
| Open risks | As described under v0.4.1 below; `AU-213` and `AU-214` remain open. |
| Next review | The project owner has not set a date. |

## v0.4.2

The repository recorded service and web client 0.4.2 and domain 0.4.0 at `bad74b59`.
There was no corresponding tag or GitHub release. The 0.4.3 notes carry forward the worker
startup and currency checks that matter when upgrading from v0.4.1.

## v0.4.1

| Field | Value |
| --- | --- |
| Version and commit | `v0.4.1`, commit `acda4419c310a63a25525b7ab492d8e6d7340c6b`, published 2026-12-25 |
| Components | Service 0.4.1 (using matcher 0.3.0), web client 0.4.1 and matcher 0.3.1. Mobile apps remain outside the tag. |
| Image | The [release notes](https://github.com/project-portfolio-management/project-portfolio-management/releases/tag/v0.4.1) report `ghcr.io/project-portfolio-management/project-portfolio-management:0.4.1` at `sha256:49f1d1f13b519eb5feae94d8fc4e919799dc1ef3403ae7a93e07a510eb4370ae`. Local registry authentication failed, so the digest was not independently verified. |
| Provenance | The release includes three CycloneDX bills of materials. Attestation verification was not performed for this entry. |
| CI | [Main CI](https://github.com/project-portfolio-management/project-portfolio-management/actions/runs/51824714149) and [Release](https://github.com/project-portfolio-management/project-portfolio-management/actions/runs/51830621103) succeeded on the tagged commit. |
| Intended use | As described under v0.2.2 below. |
| Open risks | See [accepted risks](../governance/accepted-risks.md) and the [26 December audit](../docs/audits/2026-12-26.md). |
| Next review | The project owner has not set a date. |

## v0.3.1

| Field | Value |
| --- | --- |
| Version and commit | `v0.3.1`, commit `009e21280b6907cc60a5e1ce6b35f1ee84976964`; published 2026-12-20 |
| Components | service 0.3.1 (using matcher 0.3.0), matcher 0.3.1, web client 0.3.1; mobile apps remain 0.1.0 outside the tag |
| Image | `ghcr.io/project-portfolio-management/project-portfolio-management`, digest `sha256:d6c0dedb1cc1ecf6fbb1d8321e7c1a75afc9a42ea676d555b367b195885a94d9` |
| Provenance | The attestation was made and signed in the Release run below. **Not verified for this entry:** nobody has run `gh attestation verify` against the digest |
| CI | CI run 50645264147, a push to `main`, on the tagged commit: success. Release run 50664457269: success, the bills of materials and the image scan included |
| Intended use | As `v0.2.2` below |
| Open risks | As `v0.2.2` below, and the findings of [`docs/audits/2026-12-22.md`](../docs/audits/2026-12-22.md), which read this version. Many are fixed on `main`; no release carries the fixes yet |
| Next review | ‹owner›: no date has been set |

## v0.3.0

| Field | Value |
| --- | --- |
| Version and commit | `v0.3.0`, commit `1faed3d10823abee381f70e5ccc4c878bb5b7a50`; tagged 2026-12-17 |
| Components | service 0.3.0 (still using matcher 0.2.2 in that tag), matcher 0.3.0 (published to crates.io), web client 0.3.0; mobile apps remain 0.1.0 outside the tag |
| Image | **None published for `v0.3.0`.** Release run 50156792036 passed tag verification, `cargo deny`, SBOMs and image scan, then was cancelled by the owner during the QEMU `linux/arm64` image build (no GHCR image pushed, no GitHub Release created). Superseded by `v0.3.1` |
| Provenance | Not produced (run cancelled before the image push and attestation steps) |
| CI | CI passed on `1faed3d1` (and matcher mutation check closed all 3 missed mutants) |
| Intended use | As `v0.2.2` below |
| Open risks | As `v0.2.2` below |
| Next review | ‹owner›: no date has been set |

## v0.2.2

| Field | Value |
| --- | --- |
| Version and commit | `v0.2.2`, commit `e800bd8a2adc74d1b9cf476e3773cade3d8b93b9`; published 2026-11-24 |
| Components | service 0.2.2, matcher 0.2.2, web client 0.2.2 |
| Image | `ghcr.io/project-portfolio-management/project-portfolio-management`, digest `sha256:9b9c02c7a158ac700f0c5468749cfa6a3886c55723a2e20bffec7fd789fd2faa` (tags `0.2.2`, `0.2`, `latest`, `sha-e800bd8a…`; `latest` and `0.2` move with later releases) |
| Provenance | The Release workflow's attestation step ran in the successful run below. **Not verified for this entry:** `gh attestation verify` against the digest needs a registry login, which was not available when this was written |
| CI | CI run 45474746577 on the tagged commit: success. Release run 45483109843: success. Both under the repository's GitHub Actions |
| Intended use | Portfolio and project management: plans, schedules, costs, risks, governance and oversight. Not a medical device and not for clinical decisions: it holds no clinical data and makes no clinical calculation (the MHRA reading in `docs/united-kingdom/medicines-and-healthcare-products-regulatory-agency/`; what the product is for: `spec/01-purpose-and-vision.md`). A deployer that gives it a medical purpose must run its own risk process |
| Open risks | Accepted: `governance/accepted-risks.md`. Open work: `tasks.md`, in particular PR-1 (a release publishes only a commit that passed CI, enforced by the workflow), PR-4 (deployment identity binding, built and not yet tested on a database), PR-5 (one session refresh per token generation) and SA-4 (no customer-approved support grant) |
| Next review | ‹owner›: no date has been set |

`v0.2.1` is tagged and its image was pushed, but its Release run failed before the attestation and the GitHub Release; it
was left as it is and superseded by `v0.2.2`. Do not deploy it.
