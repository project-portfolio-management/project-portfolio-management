# Taking a public roadmap down urgently (RE-39)

For the person who must get a published roadmap out of public view now, and for whoever is on call. It applies only where
the public reader is on (`PROJECT_PORTFOLIO_MANAGEMENT_PUBLIC_ROADMAPS=on`, [Deployment](deployment.md)).

**"Unpublished" in the editor is not proof of removal.** It says what this service will answer from now on. Copies made
before that are outside it. A roadmap is down when the checks below say so.

## Take it down

1. **Unpublish it.** On the plan's roadmap page, choose "Take it off the public reader…", then "Publish the change set".
   Or send `PUT /api/plans/{pid}/roadmap` with `{"published": false}` and a token that may write the plan. This is the one
   direct change a published roadmap takes (FR-16e24).
2. **If nobody who may write the plan can be reached,** an operator turns the whole reader off: set
   `PROJECT_PORTFOLIO_MANAGEMENT_PUBLIC_ROADMAPS=off` on every replica and restart. Every public roadmap then answers `404`.
   Do not stop the service instead: a cache in front may go on serving its copy while the service cannot be reached.
3. **Clear any cache in front of the reader** (a CDN or a reverse proxy) for the addresses below.
4. **Write down** the time, who decided, the addresses and what was wrong with the text.

Do not delete the plan to hide its roadmap. Unpublishing is enough, and keeps the record of what was public.

## What can still show it

| Copy | For how long | What to do |
| --- | --- | --- |
| This service | Not at all: the next read is a `404`, also for a reader that sends the `ETag` it kept | Nothing |
| A browser, or a cache that follows the answer's `Cache-Control: public, max-age=60` | Up to 60 seconds | Wait, then check again |
| A CDN or proxy set to keep answers longer, or to serve old ones when the service is down | As long as it is set to | Clear it by address; ask whoever runs it |
| A website that copies the reader into its own pages | Until it reads again, or for good if it stored the text | Ask its owner to remove it. This service does not know who reads it |
| An earlier address of the roadmap | Not at all: it answers `404` and no longer redirects while the roadmap is down (FR-16e23). A browser may remember the old redirect, which leads to a `404` | Check it as well |
| Search engines and web archives | Days or more. `PROJECT_PORTFOLIO_MANAGEMENT_PUBLIC_ROADMAPS_NOINDEX=on` asks them not to index, and only from then on | Use each one's removal request |
| Screenshots, downloads and messages | For good | They cannot be recalled |

## Check from outside

Use a network and a browser that are not signed in, and no token. Put your own address for `https://roadmaps.example`.

```bash
curl -si https://roadmaps.example/api/public/roadmaps/{slug}          # 404
curl -si https://roadmaps.example/api/public/roadmaps/{earlier-slug}  # 404, not 301; for each earlier address
curl -s  https://roadmaps.example/api/public/roadmaps                 # the list no longer names it
```

- **English and Welsh:** the reader gives every language in one answer, so one `404` covers them all. A website built on it
  may have a page for each language: open the English and the Welsh page, and search the web for the title in both.
- An `Age` header, or a `200` after the service itself answers `404`, means that a cache is answering.
- Check again after two minutes, and the next day for search results.

## When to escalate

Tell the service owner at once, and do not wait for the checks, when the text names a person, holds anything about a
patient or a secret, or was never approved to be public. If personal data was exposed, follow your organization's
personal-data-breach process ([runbook](runbook.md#escalation)); a secret is changed, not only hidden. Also escalate when:

- an address still answers `200` ten minutes after the roadmap was unpublished and the caches were cleared;
- the text is on a website, archive or search engine that you cannot get it removed from.

Unpublishing does not remove the text from this service: the roadmap, its audit trail and the backups keep it.
[Free text, and withdrawing a mistaken entry](free-text.md) says which copies a correction reaches.

## Rehearsed

On 18 December 2026, once, on one developer machine: the service from source (a debug build) with the reader on, a fresh local
PostgreSQL 19, one roadmap with one item, a Welsh title and one earlier address. No cache or website was in front of it.

| Step | Result | Time |
| --- | --- | --- |
| Before: the address, the earlier address, the list | `200`; `301` to the current address; listed | — |
| Unpublish (`PUT`, `published: false`) | `200` | 8 ms |
| The address, with no token | `404` | 3 ms |
| The address, with the `ETag` kept from before | `404`, not `304` | 3 ms |
| The earlier address | `404`, no redirect | 3 ms |
| The list | empty | 2 ms |
| Unpublish and the four checks together | | 0.1 s |
| Instead: stop the service, start it with the reader off, check the address and the list | both `404` | 0.2 s |

These are times for the service, not for people. Finding the person who may unpublish, and clearing other copies, takes far
longer. **Not rehearsed:** the steps on the screen, a CDN or proxy, a production image, several replicas, a copying
website, and a search engine's removal request.
