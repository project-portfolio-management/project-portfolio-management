# The audit feed for security monitoring

A security information and event management system (SIEM) can collect every audit row of the service by asking for the rows
after the last one it holds (SA-8). The service sends nothing: the collector asks.

```text
GET /api/auditor/feed?after=<id>&limit=<1 to 1000, default 500>
```

## The collector's token

Give the collector a token of its own with two attributes, minted by your identity service:

- `audit=feed` opens this route. Apart from it only `access=admin` does, and a policy file cannot change that.
- `scope=readonly` refuses the token every write, whatever else it holds.

Like every signed-in caller, the token can also read what your access policy opens to all: under the built-in one, plans that are not
private and the reports over them. Your policy file cannot confine it to the feed, because it is not told
the path: let your reverse proxy pass this token to `/api/auditor/feed` alone if you need that.

A row about a rate or a cost is sent with its `snapshot` replaced by `{"withheld": "no_finance_access"}` and without its
digests. If your SIEM must hold those amounts, add `finance=cost_rates` to the token, which opens the finance routes to it too.

**The feed spans every plan, private ones included.** It names people by reference in `actor` and in snapshots, and a snapshot
holds what was typed into the record. Decide who may read it in the SIEM before you turn the collector on.
Rows of redelivered webhooks (`webhook_redelivered`) written by a version before 19 December 2026 hold the whole address of the target, which some chat
services treat as a secret; later ones hold its host.

## The answer

```json
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "A page of the audit feed",
  "type": "object",
  "required": ["schema", "rows", "next_after", "more", "waiting"],
  "properties": {
    "schema": { "const": "audit-feed/1", "description": "The shape's version. A field may be added without a new one." },
    "rows": {
      "type": "array",
      "description": "Oldest first, in the order of id.",
      "items": {
        "type": "object",
        "required": ["id", "created_at", "entity_pid", "action"],
        "properties": {
          "id": { "type": "integer", "description": "Higher than that of every row before it. Ids can be missing." },
          "created_at": { "type": "string", "format": "date-time", "description": "By the clock of the instance that wrote it, so not always in the order of id." },
          "entity_pid": { "type": "string", "format": "uuid", "description": "The record changed, or the nil UUID for an act on no single record." },
          "action": { "type": "string", "description": "What was done, such as plan_created. New ones come with new versions." },
          "actor": { "type": ["string", "null"], "description": "The subject of the token, or null where there was none." },
          "snapshot": { "description": "What the action recorded: any JSON, or null." },
          "hash": { "type": ["string", "null"], "description": "SHA-256 of the row, or null." },
          "hash_sha3": { "type": ["string", "null"], "description": "SHA3-256 of the row, or null." },
          "mac": { "type": ["string", "null"], "description": "Keyed digest of the row, or null without PORTFOLIO_INTEGRITY_MAC_KEY." }
        }
      }
    },
    "next_after": { "type": "integer", "description": "Keep this, and send it as after the next time." },
    "more": { "type": "boolean", "description": "More rows can be read now: ask again at once." },
    "waiting": { "type": "boolean", "description": "A row may still come before the next one: ask again later." }
  }
}
```

A test compares the names in this schema with those the service sends.

## What the collector can rely on

- **No row is passed over.** Two transactions can commit in another order than their ids. Where an id is missing the service
  waits up to two seconds for the transactions that were writing audit rows then; if one is still open, the page ends before the missing id
  and `waiting` is true. A very long import can hold the feed for as long as it runs.
- **At least once.** Save `next_after` only after the SIEM has the page. A collector that stops in between reads the page again, so let
  the SIEM drop a second row with the same `id`.
- **Reading is on the record.** A page is recorded as `oversight_audit_feed_read` before it is sent, and such rows are in the feed like
  any other. A page that holds only those is not recorded, so a quiet service gives an empty page.

## A collector

This needs `curl` and `jq`. Put the delivery to your SIEM in the place of the `cat`, create the directory
`/var/lib/ppm-collector` for the account it runs as, and run it every minute from a timer. If it cannot save its place it stops with an error.

```sh
#!/bin/sh
# PPM_URL and PPM_TOKEN come from the environment; the place is kept in a file.
set -eu
place=/var/lib/ppm-collector/after
after=$(cat "$place" 2>/dev/null || echo 0)
while :; do
  page=$(curl --fail --silent --show-error -H "Authorization: Bearer $PPM_TOKEN" "$PPM_URL/api/auditor/feed?after=$after")
  printf '%s' "$page" | jq -c '.rows[]' | cat
  after=$(printf '%s' "$page" | jq '.next_after')
  echo "$after" > "$place.new"
  mv "$place.new" "$place"
  [ "$(printf '%s' "$page" | jq '.more')" = true ] || break
done
```

A pipe's exit status is that of its last command, so a delivery command put in the place of `cat` stops the script when it fails,
before the place is saved.

## When something is wrong

| Answer | Meaning |
| --- | --- |
| `401`, `403` | No valid token, or one without `audit=feed` or `access=admin` |
| `409` `feed_position_unknown` | No row has the id you hold, so the database was probably restored from a backup |
| `422` | `after` is negative, or `limit` is not 1 to 1,000 |

**After a restore, or a switch to a standby that was behind, go back by hand.** Rows the database had not yet are gone and their ids are given out again, to other rows. The service
can tell only while your place is higher than its newest id, so do not wait for the `409`: set the place to the highest `id` whose
row is the same in the SIEM and in the restored database, and tell the SIEM that ids after it are used a second time.

## Erasure and retention

The SIEM holds its own copy. When a person is erased or pseudonymised here, that copy does not change, and the feed sends no second version of a
row: repeat the act in the SIEM. How long the SIEM keeps rows is your decision ([retention schedule](../governance/retention-schedule.md)).

## What is not done

There is no push, no syslog or CEF format, and no filter. It has not been tried with a real SIEM. The example collector was run
against the service by hand, not in CI.
