# Supplier support-access procedure (template)

For a supplier that supports this service for a customer (SA-O5, SA-R4, SA-13). It says who may reach the service and
its data, how access is asked for and approved, and what record is kept. Each ‹supplier› or ‹customer› marker is that
party's to fill in; nothing here says either has done so.

## Two kinds of access

1. **In the application** (a support engineer signs in and reads records). The software's only time-limited grant is
   break-glass: an eligible person opens one private plan for up to four hours, with a reason and a named witness, and
   every request it opens to that plan is audited ([DPIA](dpia.md), risk 12). **A support grant that a customer
   administrator approves before it takes effect is not built** (SA-R4, SA-4). Until it is, in-application support
   access is an ordinary account the customer creates in its own identity provider, with the roles it chooses, and
   disables after use.
2. **To the infrastructure** (shell, database, cloud console, backups). The software cannot control or record this.
   This procedure and the supplier's own controls must.

## The procedure

| Step | Who | What | Record |
|---|---|---|---|
| 1. Ask | Supplier engineer | States the reason (a ticket reference), what will be reached (application or which infrastructure), and for how long | ‹supplier› ticketing system |
| 2. Approve | Customer: ‹customer› role | Approves or refuses, in writing, before access starts. No standing approval for production data | The ticket; for application access, the account the customer creates |
| 3. Grant | Supplier: ‹supplier› role | Grants just-in-time access with multi-factor authentication, for no longer than approved: ‹supplier› hours at most | ‹supplier› access log |
| 4. Work | Supplier engineer | Works only on the stated reason; reads no more than it needs; copies no data out of the deployment | Application: the audit trail. Infrastructure: ‹supplier› session recording |
| 5. Revoke | Supplier, then customer | Access ends at the approved time or when the work is done, whichever is first; the customer disables any application account | The ticket, closed with what was done |
| 6. Review | Customer | Reviews the record of each access, and all access at least ‹customer› (for example monthly) | ‹customer› |

## Who may have access

- Every engineer with production access is UK-based and vetted to ‹supplier› (BPSS, or DBS where the customer requires
  it; SA-O5). List of named engineers and their vetting dates: ‹supplier›.
- Access is from ‹supplier› managed devices only, from ‹supplier› locations.
- Emergency access without prior approval (an outage, a security incident): ‹supplier› states who may take it, tells the
  customer within ‹supplier› hours, and the review in step 6 covers it.

## What this does not cover

- Access by the customer's own staff, which the customer's identity provider and the service's roles govern.
- A breach notice, which is the contract's (SA-O1; the 2018 NHS Wales terms say "without undue delay" and give no hours).
