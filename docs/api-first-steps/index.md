# API first steps

*Ten minutes with `curl`: create two plans, catch a duplicate, add a task and read the audit trail.*

This walk-through is for someone who wants to see what the service does before reading the specification. It uses
the development profile, which has **login turned off**. Run it only on your own machine, never on a shared network,
and never with real data. To see the screens instead, follow the
[demonstration tutorial](../../locales/en-001/topics/tutorial/index.md).

Every answer shown below was returned by the service at the commit this page was written against (11 December 2026),
run from source on a local PostgreSQL 19. The Compose command in step 1 was not run for this page; the identifiers and
timestamps in your answers will differ.

## What you need

- [Git](https://git-scm.com/)
- [Podman](https://podman.io/) with Compose
- `curl`

## 1. Start the service

```sh
git clone https://github.com/project-portfolio-management/project-portfolio-management.git
cd project-portfolio-management
POSTGRES_PASSWORD=x PPM_REDIS_PASSWORD=x PPM_CURSOR_KEY="$(openssl rand -hex 32)" PPM_DEPLOYMENT_ID=try-out \
  podman compose --profile dev-insecure up -d --build --wait \
  postgres migrate api-dev-insecure
curl -s http://localhost:1241/_health/ready
```

```json
{"ok":true}
```

The first build compiles the service and takes several minutes. If port 1241 is taken, stop whatever holds it; the
profile binds that port on `127.0.0.1` only.

## 2. Create a plan, and a plan inside it

Everything is a **plan**. `kind` is a label (Portfolio, Program, Project and six more), not a separate collection, and
any plan may contain any other through `parent_ref`.

```sh
curl -s -X POST http://localhost:1241/api/plans \
  -H 'content-type: application/json' \
  -d '{"kind":"Program","name":"Ward modernisation"}'
```

```json
{
  "pid": "59b3bc39-2b45-4925-8ca5-57261bb1c485",
  "name": "Ward modernisation"
}
```

Keep the `pid`; it is the plan's identifier. Now a project inside the programme (put your own `pid` in
`parent_ref`):

```sh
curl -s -X POST http://localhost:1241/api/plans \
  -H 'content-type: application/json' \
  -d '{"kind":"Project","name":"Ward 7 refurbishment","code":"W7-REF",
       "parent_ref":"59b3bc39-2b45-4925-8ca5-57261bb1c485",
       "start_date":"2027-01-11","target_date":"2027-06-30"}'
```

```json
{
  "pid": "a60fc28e-fc41-4635-8da8-a8738bbbc27d",
  "name": "Ward 7 refurbishment"
}
```

## 3. Read them back

```sh
curl -s http://localhost:1241/api/plans
curl -s http://localhost:1241/api/plans/a60fc28e-fc41-4635-8da8-a8738bbbc27d
```

The list answers with references (`pid` and `name`), newest first. One plan answers with the whole record:

```json
{
  "alternate_names": [],
  "code": "W7-REF",
  "goals": [],
  "identifiers": [],
  "in_language": null,
  "keywords": [],
  "kind": "Project",
  "lead_ref": null,
  "name": "Ward 7 refurbishment",
  "owner_org_id": null,
  "owner_org_name": null,
  "parent_ref": "59b3bc39-2b45-4925-8ca5-57261bb1c485",
  "phase": null,
  "relationships": [],
  "same_as": [],
  "start_date": "2027-01-11",
  "status": null,
  "tags": [],
  "target_date": "2027-06-30"
}
```

A list is paged: `?limit=` (1 to 500) and the `Link: rel="next"` header carry you through it.

## 4. Catch a duplicate before it is created

Someone is about to register the same project again, with a typing slip in the name. Ask before creating:

```sh
curl -s -X POST http://localhost:1241/api/plans/check-duplicates \
  -H 'content-type: application/json' \
  -d '{"kind":"Project","name":"Ward 7 refurbishement","code":"W7-REF"}'
```

```json
[
  {
    "pid": "a60fc28e-fc41-4635-8da8-a8738bbbc27d",
    "name": "Ward 7 refurbishment",
    "score": 0.9804761904761905,
    "confidence": "High",
    "is_match": true
  }
]
```

The score is between 0 and 1, and `is_match` says whether it passed the threshold (0.85 unless configured).
Matching ignores `kind`: a duplicate filed under another label is still found. Nothing was written by this call.
How the score is worked out is in the matcher's
[specification](../../project-portfolio-management-matcher-with-rust/spec/index.md).

## 5. Search

```sh
curl -s 'http://localhost:1241/api/plans/search?q=ward'
```

```json
[
  {
    "pid": "59b3bc39-2b45-4925-8ca5-57261bb1c485",
    "name": "Ward modernisation"
  },
  {
    "pid": "a60fc28e-fc41-4635-8da8-a8738bbbc27d",
    "name": "Ward 7 refurbishment"
  }
]
```

## 6. Add a task and move it

```sh
curl -s -X POST http://localhost:1241/api/plans/a60fc28e-fc41-4635-8da8-a8738bbbc27d/tasks \
  -H 'content-type: application/json' \
  -d '{"title":"Agree decant plan with the ward sister"}'
```

The answer is the task, with `"status": "todo"` and its own `pid`. Move it (put your task's `pid` at the end):

```sh
curl -s -X PATCH http://localhost:1241/api/plans/a60fc28e-fc41-4635-8da8-a8738bbbc27d/tasks/1b7a0b55-4507-4862-a1df-5be8d6460ed3 \
  -H 'content-type: application/json' \
  -d '{"status":"in_progress"}'
```

The answer is the task again, now with `"status": "in_progress"`.
`GET /api/plans/{pid}/tasks` lists a plan's tasks with a count by status.

## 7. See what the service refuses

A rule that is broken is answered with a problem document (RFC 9457) and nothing is written.

```sh
curl -s -X POST http://localhost:1241/api/plans \
  -H 'content-type: application/json' -d '{"kind":"Project","name":""}'
```

```json
{
  "type": "about:blank",
  "title": "Unprocessable Entity",
  "status": 422,
  "detail": "name is required",
  "code": "validation"
}
```

A plan cannot be put inside one of its own descendants:

```sh
curl -s -X PUT http://localhost:1241/api/plans/59b3bc39-2b45-4925-8ca5-57261bb1c485 \
  -H 'content-type: application/json' \
  -d '{"kind":"Program","name":"Ward modernisation","parent_ref":"a60fc28e-fc41-4635-8da8-a8738bbbc27d"}'
```

```json
{
  "type": "about:blank",
  "title": "Unprocessable Entity",
  "status": 422,
  "detail": "parent_ref would create a containment cycle",
  "code": "validation"
}
```

## 8. Read the audit trail

Every write leaves a row, with a snapshot of the record and a hash chained to the row before it.

```sh
curl -s http://localhost:1241/api/plans/a60fc28e-fc41-4635-8da8-a8738bbbc27d/audit
```

```json
[
  {
    "action": "created",
    "actor": null,
    "created_at": "2026-12-11T01:33:23.107536Z",
    "entity_pid": "a60fc28e-fc41-4635-8da8-a8738bbbc27d",
    "hash": "c469d7ef0932566e95eca240dd538a66a2e7cb5132b92ee2ab03df65ea07eee6",
    "hash_sha3": "d880db173778d0cff01957364532c3e3734cc402a0647a7806d404f36d7fd628",
    "id": 2,
    "mac": null,
    "snapshot": {
      "alternate_names": [],
      "code": "W7-REF",
      "goals": [],
      "identifiers": [],
      "in_language": null,
      "keywords": [],
      "kind": "Project",
      "lead_ref": null,
      "name": "Ward 7 refurbishment",
      "owner_org_id": null,
      "owner_org_name": null,
      "parent_ref": "59b3bc39-2b45-4925-8ca5-57261bb1c485",
      "phase": null,
      "relationships": [],
      "same_as": [],
      "start_date": "2027-01-11",
      "status": null,
      "tags": [],
      "target_date": "2027-06-30"
    },
    "updated_at": "2026-12-11T01:33:23.107950Z"
  }
]
```

`actor` is `null` here because login is off. With login on it is the subject of the caller's token. `mac` is
`null` until a keyed integrity key is configured ([operations/deployment.md](../../operations/deployment.md)).

## 9. Browse the whole API

- <http://localhost:1241/swagger-ui> shows every route.
- <http://localhost:1241/api-docs/openapi.json> is the OpenAPI document.

## 10. Stop and delete everything

```sh
podman compose --profile dev-insecure down -v
```

## Where next

- [Install and use](../../INSTALL.md): the service with login on, and the front end.
- [Deployment](../../operations/deployment.md): configuration, keys, backups, upgrades.
- [The specification](../../spec/index.md): the model and every rule.
- [Frequently asked questions](../faq/index.md).

## What this page does not show

Signing in, roles and private plans (login is off here); the schedule, cost and governance features; import and
export; the front end. The answers were captured from a service run from source, not from the container image.
