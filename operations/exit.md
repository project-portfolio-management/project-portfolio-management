# When a customer leaves: the whole-deployment export

When a contract ends, the customer receives everything their deployment holds, in formats that need no software of this
project (SA-R10). One command writes it:

```sh
project-portfolio-management task deployment_export dir:/exports/acme-2026-12-19
```

**With the Compose stack,** give the container a folder of this machine to write to. Without one the export is written inside the container, and
`--rm` deletes it with the container:

```sh
mkdir -m 700 /srv/ppm-exports                              # on an encrypted disk, with room (below), outside the checkout
podman compose stop api ui                                 # for the final export
podman compose up -d --wait postgres redis
podman compose run --rm --no-deps --user 0:0 -v /srv/ppm-exports:/exports:z api \
    /app/project-portfolio-management task deployment_export dir:/exports/acme-2026-12-19
```

The export is then in `/srv/ppm-exports/acme-2026-12-19`. `--user 0:0` makes the files yours: with rootless Podman, the container's root is the person
who runs it (with Docker they belong to root).

Otherwise run it with the settings the service runs with: the same `DB_URL`, and the same `ARTIFACT_DIR`, or the stored files are not
found. `dir` must not exist yet, and the directory it is in must: the command makes the last one only. A run that failed leaves what it wrote, so give the next one a new name. Use a disk with room for the database several times over: each row is written
twice, as text.

**The export holds everything but a few columns named below**: private plans, rates and costs, the audit trail, and people's names where somebody typed them. The
command makes every file and directory readable to their owner alone and encrypts nothing. Keep it on an encrypted disk, encrypt it before it is sent, and
give the customer the key by another way.

## Before you run it

Stop the service first if this is the final export. The command reads all tables as they were at one moment, so it can run beside a
live service, but whatever is written afterwards is not in it, and a stored file deleted while it runs is reported as missing.

## What is in it

| File | Content |
| --- | --- |
| `manifest.json` | the layout's version (`deployment-export/1`), the deployment's name, the moment, the service's version and the database's newest migration; for each table its columns, those left out (`withheld`), its number of rows, and the size and SHA-256 of its two files; for each stored file its `pid`, its name, and its size and SHA-256, or the `problem` that kept it out |
| `tables/<table>.jsonl` | every row of the table, one JSON object a line (UTF-8). **This is the exact copy** |
| `tables/<table>.csv` | the same rows with a header line, for a spreadsheet |
| `files/<pid>` | each stored file, named by the `pid` of its row in the table `artifacts`, which has its name and type. The table `attachments` says which record it belongs to |
| `SHA256SUMS` | the SHA-256 of every other file. It is written last: **a directory without it is not a whole export** |

Every table of the database is exported, with every row, also the tables that the service keeps for itself (queues, sent notifications, keys
against repeated requests). Of the columns, only those named below are left out. Times are in UTC. The columns' meaning is in the service's
[specification](../project-portfolio-management-service-with-rust/spec/index.md) and its migrations.

The CSV differs from the JSON in two ways. A cell that a spreadsheet would run as a formula begins with an apostrophe, as in every CSV
of this service, and an empty cell is either an empty text or no value. Load the JSON Lines into another system, not the CSV.

## What is left out

Five columns hold credentials, or may. Their rows are exported without them, and the manifest names them
in the table's `withheld`:

| Table | Column | What it is |
| --- | --- | --- |
| `notification_sinks` | `destination` | a person's own address for notifications: whoever has a chat webhook's address can post to the chat |
| `webhook_deliveries` | `url` | the operator's webhook address, from the settings |
| `webhook_deliveries`, `sink_deliveries` | `error`, `last_error` | why a delivery failed: versions before 10 November 2026 wrote the address into it |
| `axa_idempotency` | `body` | copies of answers, kept until the retention purge so that a repeated request gets the same one |

A feed's token is held as a digest only. Everything else is as the database has it. Two places may still hold an address of that kind, and the command does not search them:
audit rows `webhook_redelivered` written by a version before 19 December 2026, and what people typed. Replace the webhook addresses the deployment used once it is closed.

## Check it

```sh
cd /srv/ppm-exports/acme-2026-12-19 && sha256sum --check --quiet SHA256SUMS   # macOS: shasum -a 256 -c SHA256SUMS
```

The command prints the number of tables, rows and stored files. It fails, after writing everything else, when a stored file is missing from the
store, cannot be read, or is no longer what was stored: it names the file's `pid` and the reason, and the file's `content` in the manifest is `null`. Find it in a
[backup](backup-and-restore.md), or tell the customer which files are lost.

The export is recorded in the audit trail as `deployment_exported`, and that row is in the export. It does not say who ran the command: write that down yourself.

## What it is not

It is not a backup: nothing here loads it back into this service ([backup and restore](backup-and-restore.md) does that with
`pg_dump`). It does not hold the service's environment settings and secrets, its logs, or the records of your identity provider. It does not erase anything.

## Erasure at exit (SA-11)

Once the customer has confirmed receipt of the verified final export (or declined one in writing) and written
authorization to destroy the deployment is recorded, erase every copy of customer data and write a dated erasure record.

### 1. Destroy hosted runtime data and volumes

For a Compose deployment, stop every profile and remove its containers and named volumes (`postgres-data`,
`ppm-artifacts`, `ppm-search`, and if used `mail-data`, `mail-config`, `postgres-demo-data`, `ppm-demo-artifacts`, and
`ppm-demo-search`):

```sh
podman compose --profile '*' down -v --remove-orphans
podman volume ls   # confirm none of the deployment's volumes remain
```

For a standalone or externally hosted deployment:

1. Stop every service, worker, and UI replica so nothing writes during removal.
2. Drop the PostgreSQL database (`dropdb <database>`) and its application role, or delete the managed database instance
   and its automated snapshots.
3. Delete `ARTIFACT_DIR` (or empty and delete the external object-storage bucket/prefix) and `SEARCH_INDEX_PATH`.
4. Flush and remove the Redis instance or namespace (`ppm:<deployment>:*`).

### 2. Destroy backups and staging copies

1. Delete every local backup directory (`/backups/ppm-backup-*`) and any incomplete temporary backup directories
   (`/backups/.ppm-backup-*.tmp.*`).
2. Delete every off-host backup copy and storage snapshot held for this deployment in object storage or at a secondary
   site. Where immutable storage locks prevent immediate deletion, record the bucket/location and its lock expiry date as
   residual retention, and rely on key destruction in step 3 for cryptographic erasure.
3. Once the customer has confirmed receipt of the final export, delete the supplier's local copy of the export directory
   (for example `/srv/ppm-exports/<deployment>-<date>`) and any encrypted transfer staging archive.
4. Delete any outside-the-database erasure-replay CSV list maintained for backup restores
   ([`operations/backup-and-restore.md`](backup-and-restore.md)) once all backups predating those erasures have been
   destroyed.

### 3. Destroy backup encryption keys and deployment secrets

1. Destroy `BACKUP_PASSPHRASE_FILE` (for example `/etc/ppm/backup.pass`), `/etc/ppm/backup.env`, and any escrow copy
   dedicated to this deployment.
2. If backups were encrypted to a dedicated per-deployment GPG key, delete the private decryption key from every
   recovery keyring (`gpg --delete-secret-and-public-keys <fingerprint>`) and revoke any published copy. If backups or
   volumes were encrypted with a KMS/HSM key dedicated to the deployment, schedule/execute key destruction.
3. Delete deployment secrets (`.env`, `.env.service`, `.env.ui`, `./secrets/*` from `compose.secrets.yaml`,
   `PPM_CURSOR_KEY`, `PROJECT_PORTFOLIO_MANAGEMENT_PSEUDONYM_SALT`, integrity MAC keys, PASETO/OIDC client credentials,
   TLS private keys, and webhook URLs) and remove the deployment's client registration from the identity provider.

### 4. Write the erasure record

Record what was destroyed, when, by whom, and under what authorization using `scripts/write-erasure-record.sh`. The
script writes a `0600` Markdown record atomically, refuses to overwrite an existing file or follow a symlink, and prints
its SHA-256 digest:

```sh
scripts/write-erasure-record.sh \
  --out /srv/ppm-records/acme-erasure-2026-12-30.md \
  --deployment acme \
  --operator "Jane Doe" \
  --authorization "CHG-2026-0412" \
  --volumes "postgres-data, ppm-artifacts, ppm-search removed via podman compose --profile '*' down -v" \
  --backups "All /backups/ppm-backup-*, off-host copies, staging export, and erasure-replay CSV deleted" \
  --keys "/etc/ppm/backup.pass, /etc/ppm/backup.env, and deployment .env/secrets destroyed" \
  --residual "None (identity provider login audit logs expire per IdP 90-calendar-day policy)"
```

`scripts/write-erasure-record.sh` computes a SHA-256 digest only and does not cryptographically sign the file. If the
contract requires a signed record, detach-sign the output file with the operator's signing key (for example
`gpg --armor --detach-sign <record>` or `ssh-keygen -Y sign`). Keep the erasure record (and any detached signature)
outside the deleted deployment for the contract's retention period and send a copy (with its SHA-256) to the customer.
