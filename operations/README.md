# Operations pack

Everything an operator needs to run the service, keep it safe, and bring it
back. Each guide says what was **tested** and what was not.

| Guide | Use it to |
|---|---|
| [Deployment](deployment.md) | stand the service up with Compose, configure it, put it behind TLS, scale it |
| [Operating commitments](commitments.md) | one page: what is committed about backups, recovery, support and data requests, and what is not offered |
| [Recovery objectives](recovery-objectives.md) | read the stated recovery point and recovery time targets, and what each backup mode guarantees |
| [Backup and restore](backup-and-restore.md) | back up the database and the artifact store, restore them, and run the restore drill |
| [Free text, and withdrawing a mistaken entry](free-text.md) | know what free text may hold, where saved text is copied, and how to withdraw a name or detail that should never have been typed (OA-4) |
| [Release evidence](release-evidence.md) | see, for each release, the commit, the image digest, the CI and Release runs, the intended use and the open risks (OA-5) |
| [Self-hosted OCI registry with zot](oci-registry-with-zot.md) | run a replaceable OCI registry (zot), verify portable `.oci.tar` releases, and deploy by digest |
| [Upgrade and migration](upgrade-and-migration.md) | move to a new version safely, and roll back |
| [Runbook](runbook.md) | diagnose a symptom and act: refusals at start-up, `401`, `429`, `500`, slow, disk, search, keys |
| [When a customer leaves](exit.md) | export the whole deployment: every table as JSON Lines and CSV, every stored file, a manifest and digests (SA-10) |
| [The audit feed for security monitoring](audit-feed.md) | let a SIEM collect every audit row, with a read-only token, the schema and an example collector (SA-8); not tried with a real SIEM |
| [Sign in with Microsoft Entra ID](sign-in-with-entra.md) | let people sign in through Entra (OpenID Connect), directly or through Keycloak |
| [Mobile apps on managed and personal devices](mobile-devices.md) | supply the apps' server settings from device management, distribute them, end a person's access, and know what the service does not do; not tried on a real managed device |
| [The demonstration](demo.md) | a compose profile (`--profile demo`) that fills the app with fictitious data and signs you in as `example@example.com`; never for real data |
| [Email with Stalwart](email-with-stalwart.md) | an optional Podman/compose mail server (`--profile mail`) for notifications; setup is by hand and delivery is not verified |
| [What stays out of a public repository](public-repository.md) | know what may be written in this repository's guides, and run the scan that keeps private identifiers out (RE-30) |
| [Taking a public roadmap down urgently](roadmap-withdrawal.md) | unpublish a roadmap now, know what can still show it, and check from outside (RE-39) |
| [The DHCW Roadmap Editor](dhcw-roadmaps-editor.md) | a paper mapping of the DHCW Roadmap Editor's repository port onto this service's routes, with each gap; nothing built or offered (RE-5) |

The scripts live in [`../scripts`](../scripts): `backup.sh`, `restore.sh`,
`restore-test.sh`, `check-backup-age.sh`. The CI job `restore` runs the restore
drill on every push, and reads the restored copy through the service (`restored-probe.sh`).

Related: the information governance pack is in [`../governance`](../governance).
