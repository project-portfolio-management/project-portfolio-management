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
| 5 | Telemetry collector ‹supplier› (if not the supplier's own) | Receives traces and metrics | Routes, status codes and timings; no request or response bodies | ‹supplier› | ‹supplier› | ‹customer› |
| 6 | Virus scanner ‹supplier› (if used and not the supplier's own) | Scans uploaded attachments | The whole bytes of every attachment, over plain TCP: run it inside the same network | ‹supplier› | ‹supplier› | ‹customer› |

**Not sub-processors of the supplier.** A chat service a user sends their own notifications to is chosen by that user,
not by the supplier; there is no switch to turn the chat kinds off, so a customer that forbids them blocks that traffic
at the network edge ([data-flow diagram](data-flow.md), Known limits). Event and webhook targets are configured by the
operator for the customer, and the workforce-service bridge reaches a service the customer names.

**Where the list comes from.** Every outbound host the service or the operator interface can reach is a setting listed
in [the deployment guide](../operations/deployment.md), "Outbound hosts" (SA-R2), and a test fails if a new one is not
listed. A row above with no matching setting, or a setting with no row, is a gap to explain.

**Review.** Last reviewed ‹supplier›, by ‹supplier›. Review it at each change of provider and at least yearly.
