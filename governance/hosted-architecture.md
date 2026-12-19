# Hosted architecture and data flow (template)

For a supplier that hosts this service for one or more customers (SA-13). It shows the two rules a buyer asks about
first: **one customer, one deployment** (SA-R1, SA-R13) and **every copy in the UK** (SA-O4). Each ‹supplier› marker is
the supplier's to fill in; nothing here says a supplier has done so. The service's own flows, and what crosses each
boundary, are in the [data-flow diagram](data-flow.md); this page adds where the supplier puts them.

```mermaid
flowchart LR
  subgraph UK["United Kingdom: ‹supplier› region(s)"]
    subgraph A["Deployment for customer A (its own network)"]
      AUI["Front-end server"]
      API_A["API service\nDEPLOYMENT_ID = ‹customer-a›"]
      DB_A[("PostgreSQL: customer A only")]
      FS_A[("File store: customer A only")]
      RD_A[("Redis: the service's cache and the\ninterface's sessions, customer A only")]
      IX_A[("Search index: customer A only")]
    end
    subgraph B["Deployment for customer B (its own network)"]
      API_B["API service\nDEPLOYMENT_ID = ‹customer-b›"]
      DB_B[("PostgreSQL: customer B only")]
    end
    BK_A[("Encrypted backups of the database and file store, customer A\n‹supplier›: UK region")]
    DR_A[("Disaster-recovery copy, customer A\n‹supplier›: UK region")]
    OPS["Supplier operations\n‹supplier›: staff location, vetting\nand access controls"]
  end
  IDP_A["Customer A's identity provider\n(Entra ID, NADEX through Entra ID, or Keycloak)"]
  USERS_A["Customer A's staff"]

  USERS_A -- "HTTPS" --> AUI
  AUI --> API_A
  API_A --> DB_A
  API_A --> FS_A
  API_A --> RD_A
  AUI -. "sessions, if OIDC_SESSION_STORE=redis" .-> RD_A
  API_A --> IX_A
  AUI -- "sign-in" --> IDP_A
  API_A -- "verifies tokens" --> IDP_A
  DB_A -. "scheduled, encrypted" .-> BK_A
  FS_A -. "scheduled, encrypted" .-> BK_A
  BK_A -. "replicated" .-> DR_A
  OPS -. "approved access only\n(support-access procedure)" .-> API_A
  API_B --> DB_B
```

## What the diagram claims, and what makes it true

| Claim | What the software does | What the supplier must state |
|---|---|---|
| One customer per deployment | No table has a tenant column (`no_table_has_a_tenant_column`, SA-R1); a production start needs `PROJECT_PORTFOLIO_MANAGEMENT_DEPLOYMENT_ID` (SA-R13) | That no database, file store, Redis, search index or backup is shared between customers (keys in Redis begin with the deployment's name, the interface's session keys only when its `PPM_DEPLOYMENT_ID` is set; that keeps mistakes apart, not a holder of the Redis password): ‹supplier› |
| Every copy in the UK | Nothing: the software does not know where it runs. Every outbound host is a setting ([Outbound hosts](../operations/deployment.md), SA-R2) | The region of each box above, including backups and the disaster-recovery copy: ‹supplier› |
| Encrypted in transit and at rest | TLS at the edge, HSTS; backups can be encrypted. Some internal links are plain text by default (telemetry, and Redis in the Compose stack): [who encrypts what](../operations/deployment.md) lists them (SA-R9) | Which layer encrypts storage and backups, and who holds the keys: ‹supplier› |
| Support access is approved | Break-glass for private plans, audited (a customer-approved support grant is not built, SA-R4) | The [support-access procedure](support-access-procedure.md), filled in |
| Sub-processors are known | The outbound hosts list | The [sub-processor register](sub-processor-register.md), filled in |

Not shown: the supplier's own corporate systems (ticketing, e-mail, monitoring dashboards), which may hold support
correspondence about the customer. List any that do in the sub-processor register.
