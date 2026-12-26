# Backup and restore

The scripts are in [`../scripts`](../scripts). They need `pg_dump`, `pg_restore`
and `psql` **at least as new as the server** (a PostgreSQL 19 server needs
version 19 tools), or you run them inside the database container (below).

## What is backed up

- the **database**, as a `pg_dump` custom-format file (`db.dump`);
- the **artifact store** (uploaded attachments, export files) as `artifacts.tar.gz`;
- a `MANIFEST` (when, server version, migration count and latest migration, read from `_sqlx_migrations`, or
  from `seaql_migrations` on a database not yet migrated by sqlx; row count per table) and `SHA256SUMS` over all of it.

The search index is not backed up; it is rebuilt (`task search_reindex`). Nor are privileges, so that a restore works under
another role: `restore.sh` takes the right to run the outbox's two trigger functions from `PUBLIC` again, and any grant of your own is yours
to repeat. If you restore with `pg_restore` alone, run
`REVOKE ALL ON FUNCTION axa_outbox_owe(), axa_outbox_follow() FROM PUBLIC;` after it.

## Take a backup

```sh
DB_URL=postgres://user:pass@db-host:5432/project_portfolio_management \
ARTIFACT_DIR=/var/lib/ppm/artifacts \
  scripts/backup.sh -o /backups
# -> /backups/ppm-backup-20261010T020000Z-a1B2c3/{db.dump,artifacts.tar.gz,MANIFEST,SHA256SUMS}
```

The script builds in a private directory on the backup filesystem and publishes
the uniquely named directory only after every expected file and checksum is
complete. Before encryption, it checks gzip integrity and reads the tar archive for
both local and streamed artifact stores. An empty archive is valid. Concurrent runs
in the same second keep separate outputs.
A failed run removes its own private directory and leaves every published backup
alone. A configured local artifact directory that is missing refuses the run
before `pg_dump`. Copy a completed directory **off the machine** (object storage,
another site) and keep it encrypted. The script can do the encrypting (needs `gpg`):

```sh
# a passphrase kept in a file (mode 0600) OUTSIDE the backup location ...
BACKUP_PASSPHRASE_FILE=/etc/ppm/backup.pass scripts/backup.sh -o /backups
# ... or a public key, so the machine that makes backups cannot read them back
BACKUP_GPG_RECIPIENT=backups@example.org scripts/backup.sh -o /backups
# -> db.dump.gpg, artifacts.tar.gz.gpg, MANIFEST (readable), SHA256SUMS (over the encrypted files)
```

`scripts/restore.sh` decrypts into a private temporary directory that is removed
on exit (set `BACKUP_PASSPHRASE_FILE`, or have the private key in the gpg
keyring); a wrong key stops before the database is touched, and a changed file
fails the checksum before any decryption. **Losing the key or passphrase loses
the backup.** The restore drill also runs encrypted in CI. The dump
contains personal data (see the [retention schedule](../governance/retention-schedule.md)).

### With the Compose deployment

The database lives in a container and the `api` image is `FROM scratch` (no shell or `tar`), so run `pg_dump` in
`postgres` and archive the artifact volume with a read-only helper container (from the directory of `compose.yaml`,
with the password that is in your `.env`):

```sh
export DB_URL=postgresql://ppm:$POSTGRES_PASSWORD@localhost:5432/project_portfolio_management
export PG_DUMP="podman compose exec -T postgres pg_dump"
export PSQL="podman compose exec -T postgres psql"
export ARTIFACT_TAR_CMD="podman run --rm --read-only --cap-drop=ALL --security-opt=no-new-privileges --user 1000:1000 -v project-portfolio-management_ppm-artifacts:/artifacts:ro --entrypoint tar project-portfolio-management-postgres:local -C /artifacts -cz ."
scripts/backup.sh -o /backups
```

(`podman compose` works the same. Use `api-dev-insecure` instead of `api` if that
is the service you run.)

### Schedule it, and watch it

Cron gives a job almost no environment, so put the settings in a file that only the user running the job can read
(`chmod 600 /etc/ppm/backup.env`). For the Compose stack:

```sh
# /etc/ppm/backup.env
export PATH=/usr/local/bin:/usr/bin:/bin
export DB_URL='postgresql://ppm:<the password>@localhost:5432/project_portfolio_management'
export PG_DUMP="podman compose exec -T postgres pg_dump"
export PSQL="podman compose exec -T postgres psql"
export ARTIFACT_TAR_CMD="podman run --rm --read-only --cap-drop=ALL --security-opt=no-new-privileges --user 1000:1000 -v project-portfolio-management_ppm-artifacts:/artifacts:ro --entrypoint tar project-portfolio-management-postgres:local -C /artifacts -cz ."
export BACKUP_PASSPHRASE_FILE=/etc/ppm/backup.pass     # leave out for a backup that is not encrypted
export XDG_RUNTIME_DIR=/run/user/$(id -u)              # rootless Podman finds its socket here; cron does not set it
export PODMAN_COMPOSE_WARNING_LOGS=false               # or cron mails one notice for each table
```

Without Compose, leave out `PG_DUMP`, `PSQL`, `ARTIFACT_TAR_CMD` and the two lines for Podman, and add `export ARTIFACT_DIR=…`, the store's directory.
`DB_URL` then names your database's own address, and `BACKUP_PASSPHRASE_FILE` stays. With neither `ARTIFACT_DIR` nor `ARTIFACT_TAR_CMD`,
a backup holds the database alone, and its `MANIFEST` says `artifacts=skipped`.

```cron
# nightly at 02:00; the RPO in recovery-objectives.md assumes this interval
0 2 * * *  . /etc/ppm/backup.env && cd /srv/ppm && scripts/backup.sh -o /backups
# complain if the newest backup is older than the RPO (24 h here), checked hourly; cron mails what is printed, or put your own alert after ||
0 * * * *  cd /srv/ppm && scripts/check-backup-age.sh /backups 24 || echo "ppm backup is stale"
```

Also prune old backups by your retention policy (keep at least the most recent
verified one).

## Restore

1. **Stop the service** that writes to the target database, and close the way in for everyone else (your proxy) until step 6 is done.
2. If the old database can still be read, count the erasures made since the backup ([below](#repeat-the-erasures-made-since-the-backup)).
3. Create an empty database (`createdb`), keep the old one under another name ([below](#keep-the-old-database)), or use `-f` to replace what is there.
4. **Clear the search index**: delete everything in `SEARCH_INDEX_PATH`. It is not in the backup, and an old one still finds what was written
   after it. The service builds an empty one again when it starts (run `task search_reindex` if you turned `SEARCH_BOOT_REINDEX` off).
5. Restore, then start the service; migrations are already applied (they are in
   the dump), and the one-shot `migrate` job is a no-op. Restore a backup taken
   before the move to sqlx migrations only to run the version it came from: the
   newer binary would bridge it again on its first `db migrate`
   ([Upgrade and migration](upgrade-and-migration.md#upgrading-to-sqlx-migrations)), which is safe but
   is an upgrade, not a restore.
6. **Repeat the erasures** made since the backup, before anybody else uses the service.

```sh
scripts/restore.sh /backups/ppm-backup-20261010T020000Z-a1B2c3 \
    postgres://user:pass@db-host:5432/project_portfolio_management \
    -a /var/lib/ppm/artifacts
```

`restore.sh` verifies `SHA256SUMS` first and **refuses** on any mismatch. Then it looks at the database:

- **Without `-f` the database must be empty.** Anything that somebody made in it, in any schema or in none, is named, and the restore refused.
- **With `-f` it replaces the whole `public` schema**, where the service keeps everything it has. Every table, view, sequence, function and type
  there is dropped, those that a newer release added and any table of your own included, and what the backup holds is put there. It names the
  tables that the backup does not have before it drops them.
- **Anything outside `public` is named, and the restore refused, also with `-f`**: another schema, such as one for reports, even if the backup holds it
  too, and what is in no schema, such as a cast, a foreign server, a language, a publication, an event trigger or a large object. Restore into a new database instead.
- **Two things may be there in both cases:** default privileges, and an extension that the backup has too and that keeps no tables of its own. Such an extension stays as it is.
  **It must belong to the role that restores**, or that role must be a superuser: the backup also sets the extension's comment, and otherwise the restore stops with
  `must be owner of extension btree_gist` and is undone. Then use a new database without the extension: the restore makes it, as its database's owner may.

A backup that holds large objects is refused too, as `pg_restore` writes them in a transaction of their own. The service makes none. For such a backup run
`pg_restore --single-transaction --no-owner --no-privileges --dbname=<the new, empty database> db.dump`, and the `REVOKE` [above](#what-is-backed-up).

It drops nothing else to make room. The database restore, the drops included, runs in a single transaction, so if something still clashes, or the
restore fails or is stopped (`Ctrl-C`, or `TERM`), the target is as it was. When it ends early, `restore.sh` says in what state it leaves the database and the files.

#### Keep the old database

This loses nothing, whatever the old database holds, and there is a way back. It needs the room for both, and nobody may be connected to the old one:

```sh
psql postgres://user:pass@db-host:5432/postgres -v ON_ERROR_STOP=1 \
  -c "alter database project_portfolio_management rename to project_portfolio_management_old" \
  -c "create database project_portfolio_management template template0"
```

Give the new one the owner that the old one had (`owner …`), if that is not the role you connect with. Then run `restore.sh`; if the file store is not empty it needs `-f`, which finds nothing to
drop in the new database. What you had made outside `public` and is not in the backup you make again from the old one; settings and privileges
given to the old database itself (`alter database … set`, `grant … on database`) stay with it, so repeat those too. Drop the old database when you no longer need it: it holds personal data.

With `-a`, the artifact directory is checked and the archive unpacked into a
`.restore-staging.*` directory inside it **before** the database is touched, so
it needs room for the old and the new files at once. The old files are removed
only after the database restore succeeds. The database and the files are not one
transaction: if the script stops after "restoring the artifact store", run it
again with `-f`. With `ARTIFACT_UNTAR_CMD`, as below, the archive is checked first, and `ARTIFACT_FIND_CMD` shows whether the store is empty: if it is not,
`restore.sh` refuses without `-f`, and with `-f` it deletes what is there only after the database restore succeeds. It looks again after deleting: if an old file
is left, it says so, fails, and restores no file. With `-f` and no `ARTIFACT_FIND_CMD` nothing is deleted, and it says that.
Give `-a` or `ARTIFACT_UNTAR_CMD`, not both: it refuses both together. **Keep the backup outside the file store**: `-f` empties the store, so a backup inside it is refused.

With Compose, on new, empty volumes. **Over a database or files that are there it refuses. To replace both, add `-f` to the line that runs `restore.sh`:**

```sh
podman compose --profile ui stop api ui &&
podman compose up -d --wait postgres redis &&
export DB_URL=postgresql://ppm:$POSTGRES_PASSWORD@localhost:5432/project_portfolio_management &&
export PSQL="podman compose exec -T postgres psql" &&
export PG_RESTORE="podman compose exec -T postgres pg_restore" RESTORE_FROM_STDIN=1 &&
# the files: how to see what is in the volume, and how to unpack into it; restore.sh runs both
export ARTIFACT_FIND_CMD="podman run --rm --read-only --cap-drop=ALL --security-opt=no-new-privileges --user 1000:1000 -v project-portfolio-management_ppm-artifacts:/artifacts --entrypoint find project-portfolio-management-postgres:local /artifacts -mindepth 1" &&
export ARTIFACT_UNTAR_CMD="podman run --rm -i --read-only --cap-drop=ALL --security-opt=no-new-privileges --user 1000:1000 -v project-portfolio-management_ppm-artifacts:/artifacts --entrypoint tar project-portfolio-management-postgres:local -C /artifacts -xz" &&
export BACKUP_PASSPHRASE_FILE=/etc/ppm/backup.pass &&      # for a backup made with it
scripts/restore.sh /backups/ppm-backup-20261010T020000Z-a1B2c3 "$DB_URL" &&    # add -f before the && to replace what is there
podman run --rm --read-only --cap-drop=ALL --security-opt=no-new-privileges --user 1000:1000 -v project-portfolio-management_ppm-search:/search --entrypoint find project-portfolio-management-postgres:local /search -mindepth 1 -delete &&    # the search index
podman compose up -d --wait api                            # start the service (migrate has nothing to do)
```

The steps are joined with `&&`, so that nothing after a refusal runs: the service stays stopped. (Use `api-dev-insecure` instead of `api` if that is the service you run.) Do not unpack `artifacts.tar.gz` by hand: in an encrypted backup it is
`artifacts.tar.gz.gpg`, which only `restore.sh` decrypts. For a [roll back](upgrade-and-migration.md#roll-back), leave the last line to that guide.

### Repeat the erasures made since the backup

A restore brings back everyone who was erased after the backup was made, and it loses the audit rows which say that somebody was. Those rows
(`subject_erased`, `subject_pseudonymised`) do not say who, on purpose, so nothing in the database can tell you. **Keep a list outside it**, and add a line each time
an erasure is applied:

```csv
applied_utc,route,reference
2026-12-03T10:15Z,erase,person:<the reference given in the route>
2026-12-09T14:02Z,outbox_erase,<the pid of the record, not the text>
```

- **The reference** is what `POST /api/admin/subjects/{subject}/erase` (or `/pseudonymise`) was given. The service finds people by nothing else, so
  the list needs it. One form is enough: `<id>`, `person:<id>` and `worker:<id>` find the same rows. A person who has had two identifiers needs two lines.
- **Nothing more**: no name, no e-mail address, no reason. For text that was withdrawn ([free text](free-text.md)) write the record's `pid`, never the text: after the
  restore it is in the record again, or in its audit trail.
- The list is personal data. Keep it apart from the database, its files and the backups, encrypted, readable by those who handle these
  requests. **Delete a line once every backup made before its date has been deleted**: from then on no restore can bring that person back.

Before you replace a database that can still be read, check that the list is whole. The number of rows must be the number of lines
since the backup, whose time is `created_utc` in its `MANIFEST`:

```sh
$PSQL "$DB_URL" -c "select created_at, action from audit_logs where created_at > '2026-10-10T02:00:00Z'
  and action in ('subject_erased', 'subject_pseudonymised', 'outbox_erased') order by created_at"
```

After the restore, with an administrator's token (`access=admin`), for each line later than the backup, by the route it names:

```sh
REFERENCE=person:...                                       # from the list
subject="http://localhost:1241/api/admin/subjects/$REFERENCE/erase"
curl -fsS -X POST -H "Authorization: Bearer $TOKEN" "$subject"              # a preview: how many rows hold the reference
curl -fsS -X POST -H "Authorization: Bearer $TOKEN" "$subject?apply=true"   # erase them
```

Keep `PSEUDONYM_SALT` and `ERASURE_POLICY` as they were: with the same salt a person gets the same pseudonym again. For an `outbox_erase` line, withdraw the text again
([steps 1 to 3](free-text.md#withdrawing-a-mistaken-entry)). If you run `task retention_purge` by hand, run it again too.

## The restore drill

A backup that has never been restored is a hope. `scripts/restore-test.sh`
proves it:

```sh
DB_URL=postgres://user:pass@db-host:5432/project_portfolio_management \
  scripts/restore-test.sh
```

It takes a backup of the source, restores it into a scratch database, and fails
unless **the migration history is identical** (`_sqlx_migrations`, and `seaql_migrations` where a database
migrated before the move to sqlx keeps it), **the schema is the same** (tables, constraints, indexes, triggers and
functions, but for the text casts and brackets in check constraints and lists of words, which PostgreSQL rewrites), **every sequence is where it was**, **every table
has the same rows and the same content digest**, and the **restored artifact file count matches**.
Both plain and encrypted archives are extracted into the drill's private directory, including when
the deployment sets `ARTIFACT_UNTAR_CMD` for a live restore. With a local artifact directory the drill
also compares every path and file's bytes with the source. Run it against a quiet copy so that a
concurrent upload or purge cannot change the comparison. With `ARTIFACT_TAR_CMD` the drill verifies
the archive checksum and restored count. A database-only drill omits the store settings. If a store
was configured but the backup omitted it, the drill fails.
`-t COMMAND` runs a command against the restored database before it is dropped
(`RESTORED_DB_URL` and `RESTORED_ARTIFACT_DIR` are exported). CI runs `scripts/restored-probe.sh check` there, and you
can: it starts the service on the copy, reads every plan that is not private and every file attached to one, compares
each file's SHA-256, and creates a plan. It needs the service's program (`SERVICE`), `curl` and `jq`. The service then has
sign-in off, so it listens on `127.0.0.1` only. It gets none of your environment and its notification dispatcher is off, so
no webhook, notification or mail is sent from the copy, and the probe checks that none was tried; anyone signed in to that machine could still read it while it runs. `-k` keeps the scratch database so you can
inspect it and time the restore.

The CI job `restore` runs this on every push. Run it yourself on production
data on a schedule (weekly is reasonable) against a copy, and record the date
and the elapsed time.

### What was verified when this was written

- the drill passes on a database with 109 tables and real rows, and the 153
  request tests pass against the restored copy (since 18 December 2026 the probe above runs there instead: those tests empty
  the tables first, so they said nothing about the rows that were restored);
- a flipped byte in `db.dump`, a non-empty target without `-f`, a stale backup,
  a missing backup directory and a failing follow-up command are all refused or
  reported (exit status checked);
- a full Compose disaster exercise: upload a file, back up through the
  containers, **delete every volume**, restore, and the plan and the
  byte-identical attachment came back;
- on 22 December 2026, on a small Compose stack: the cron example with an empty environment (on macOS, so not the `XDG_RUNTIME_DIR` line), an
  encrypted backup, and a Compose restore over a database that had one table more and files that had changed. Since then the commands for the files
  have changed (`ARTIFACT_FIND_CMD`, 23 December), and those above have been tried only with stand-ins;
- on 23 December 2026, on PostgreSQL 19 and 18: the rules for the database above, by `scripts/test-restore-replace.sh`, which CI runs, and a restore with `-f` over
  the service's whole schema with 50 plans.

Not verified: very large databases (time them yourself), and Mode B point-in-time recovery (it is your database platform's feature).
