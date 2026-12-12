# Sub-processor register (template)

For a supplier that hosts and supports this service for a customer (SA-O4, SA-13). Every organization that processes
the customer's data on the supplier's behalf has one row. Each ‹supplier› marker is the supplier's to fill in; nothing
here says a supplier has done so. Keep the register with the contract and send the customer each change before it takes
effect.

**Before the first row.** The NHS Wales services terms (2018 edition) say "The Authority does not consent to the
Contractor appointing any third party processor of Personal Data" (clause 35). A hosted deployment uses at least a
cloud provider, so the customer's written consent to each row below must be in the contract
([supplier assurance](../spec/supplier-assurance.md), SA-O4). This register is how that consent is asked for and
recorded; it does not give it.

| # | Sub-processor | What it does for this deployment | Data it can reach | Where it processes (country, region, and any disaster-recovery copy) | Attestation (ISO/IEC 27001, SOC 2, Cyber Essentials Plus; certificate number and expiry) | Customer consent (date, reference) |
|---|---|---|---|---|---|---|
| 1 | Cloud or hosting provider ‹supplier› | Runs the service, the database and the file store | Everything the deployment holds | ‹supplier› | ‹supplier› | ‹customer› |
| 2 | Backup storage ‹supplier› (if not row 1) | Holds encrypted backups | A full copy, encrypted | ‹supplier› | ‹supplier› | ‹customer› |
| 3 | Mail relay ‹supplier› | Sends notification e-mail | The address a user entered for their own notifications, and the notification text | ‹supplier› | ‹supplier› | ‹customer› |
| 4 | Identity provider ‹supplier› (only if the supplier runs or contracts it; usually the customer's own) | Signs people in | The person's sign-in and the claims it issues | ‹supplier› | ‹supplier› | ‹customer› |
| 5 | Telemetry collector ‹supplier› (if not the supplier's own) | Receives traces, metrics and logs | Routes, status codes, timings and log lines; no request or response bodies, but a log line can name a record or a person's reference | ‹supplier› | ‹supplier› | ‹customer› |
| 6 | Virus scanner ‹supplier› (if used and not the supplier's own) | Scans uploaded attachments | The whole bytes of every attachment, over plain TCP: run it inside the same network | ‹supplier› | ‹supplier› | ‹customer› |
| 7 | Managed Redis ‹supplier› (if not row 1) | The service's response cache (required in production), and the operator interface's sessions when `OIDC_SESSION_STORE=redis` | Cached answers, which hold record content, and session records, which hold refreshed tokens; neither store's keys are separated by deployment, so neither is ever shared between customers | ‹supplier› | ‹supplier› | ‹customer› |
| 8 | Event broker ‹supplier› (only with the Fluvio relay, if the supplier runs or contracts it) | Receives every relayed event | Each event: the kind of change, the record's reference and the actor's reference, and a plan's name | ‹supplier› | ‹supplier› | ‹customer› |
| 9 | Webhook targets and the workforce service ‹supplier› (each one the supplier, not the customer, chooses or hosts) | Receives events, or the bridge's calls | As the [data-flow diagram](data-flow.md) says for that flow | ‹supplier› | ‹supplier› | ‹customer› |

**When a row counts.** In a hosted deployment the supplier is the operator, so any target the supplier picks or runs is
its sub-processor (rows 8 and 9). A webhook target, broker or workforce service the customer names and runs is the
customer's own, not the supplier's sub-processor: say so in the register rather than leaving it out.

**Not sub-processors of the supplier.** A chat service or mail address a user sends their own notifications to is chosen
by that user. To stop delivery to every such destination, set `PROJECT_PORTFOLIO_MANAGEMENT_SINKS_TICK_SECS=0` (nothing
is delivered unless an administrator dispatches it; [Outbound hosts](../operations/deployment.md)), or block that
traffic at the network edge ([data-flow diagram](data-flow.md), Known limits).

**Where the list comes from.** Every outbound host the service or the operator interface can reach is a setting listed
in [the deployment guide](../operations/deployment.md), "Outbound hosts" (SA-R2), and a test fails if a new one is not
listed. A row above with no matching setting, or a setting with no row, is a gap to explain.

**Review.** Last reviewed ‹supplier›, by ‹supplier›. Review it at each change of provider and at least yearly.
