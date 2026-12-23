# Assurance checklist

What an assessor at a health body or a government department, in any country, will ask for, who
owns each item, what the project can supply, and what only the deployer can do.
Nothing here is done by the software alone. Items marked **open** have not been
done for this project.

| # | Assurance | Owner | What the project supplies | State |
|---|---|---|---|---|
| 1 | Penetration test of your deployment (web, API, authentication, file upload) | Deployer, with a certified tester | A passive scan runs in CI (`.zap/`); the security policy ([SECURITY.md](../SECURITY.md)); the threat-relevant defaults ([NFR-12 to NFR-14](../spec/07-non-functional-requirements.md)) | **open** |
| 2 | Accessibility audit with assistive technology (screen reader, magnification, voice control, keyboard-only) and users with disabilities | Deployer or supplier | An automated WCAG 2.2 AA audit of every route; the [accessibility statement](accessibility-statement.md) | **open** |
| 3 | Clinical safety assessment, if any clinical content could ever be entered | Deployer's clinical safety officer | A statement that the software is non-clinical ([DTAC checklist](dtac-checklist.md)) | **open**, only if clinical content is in scope |
| 4 | Data protection impact assessment, signed by the controller | Deployer's data protection officer | A pre-filled [DPIA](dpia.md), [record of processing](record-of-processing.md), [data-flow diagram](data-flow.md), [retention schedule](retention-schedule.md) | **open** |
| 5 | Disaster-recovery exercise on your hosting, against your recovery targets | Deployer | Backup and restore scripts, [recovery objectives](../operations/recovery-objectives.md), a CI drill | **open** for your environment |
| 6 | Hosting assurance (certified data centre, data location, transfers) | Deployer | None built in; the software makes no transfers by itself | **open** |
| 7 | Identity provider configuration: multi-factor authentication, conditional access, role mapping | Deployer | [Sign-in guide](../operations/sign-in-with-entra.md) | **open** |
| 8 | Supplier due diligence: who is the supplier, what is the support commitment | Deployer | [`MAINTAINERS.md`](../MAINTAINERS.md), [`GOVERNANCE.md`](../GOVERNANCE.md), [AI statement](../AI_STATEMENT.md), software bill of materials and build provenance with each release | **open** |
| 9 | Independent code review or security audit of the source | Deployer or funder | The source, the specification, the tests | **open** |
| 10 | Load and capacity test at your volumes | Deployer, or the project (RG-11) | `scripts/load-test.mjs` and the recorded results in [`BENCHMARKS.md`](../BENCHMARKS.md) (one machine, login off, order of magnitude only) | **open** for your volumes |
| 11 | Access recertification process (who reviews who has what, how often) | Deployer | Access records; `GET /api/access-review` lists the standing grants as a spreadsheet (what people recorded, not what the identity provider enforces) | **open** |
| 12 | Incident response and breach notification process | Deployer | The [runbook](../operations/runbook.md) gives the technical steps | **open** |
| 13 | Language-duty review (Welsh or others) by a professional translator | Deployer or supplier | [Review record](welsh-translation-review.md) and a CSV export for the translator | **open** |
| 14 | Records management: retention periods agreed, purge scheduled, legal hold procedure | Deployer's records manager | Retention schedule; the purge task; no legal-hold feature | **open** |
| 15 | Data processing agreement under UK GDPR Article 28, with sub-processors and the breach-notice period (SA-O1) | Supplier and controller | The pre-filled [DPIA](dpia.md), [record of processing](record-of-processing.md) and [data-flow diagram](data-flow.md) | **open** |
| 16 | Supplier onboarding with the buyer's information-governance scheme, before go-live (SA-O2) | Supplier | The [supplier assurance requirements](../spec/supplier-assurance.md) say what the code does and does not do | **open** |
| 17 | Cyber security certification for the hosting and support operation at the level the buyer rates the contract (SA-O3; WHC (2017) 025: Cyber Essentials Plus for Moderate, plus work towards ISO/IEC 27001 for High) | Supplier | The [assurance mapping](assurance-mapping.md) lines up controls; a certificate is of an organization, not of software | **open** |
| 18 | Sub-processor register: cloud, email relay and backup storage, each with location and attestation (SA-O4) | Supplier | Every host the service reaches is one an operator names in a setting, and the [deployment guide](../operations/deployment.md) lists those settings; the project names no provider; a [register template](sub-processor-register.md) to fill in | **open** |
| 19 | Support staff based and vetted as the contract requires; privileged access just-in-time, recorded and approved (SA-O5) | Supplier | Break-glass access to a private plan is audited; a support grant that a customer administrator approves is not built (SA-4), and access to the hosting is outside the software | **open** |
| 20 | Yearly independent IT health check of the hosted service, with role separation and the supplier's own access in scope (SA-O6) | Supplier, with a CHECK or CREST tester | The passive CI scan (item 1), which is no substitute; a [scope for testers](health-check-scope.md) with the roles and the cases most worth trying | **open** |
| 21 | A stated time from an advisory to a deployed fix (SA-O7) | Supplier | Advisory checks in CI and release, bills of materials with each release; [SECURITY.md](../SECURITY.md) states acknowledgement targets only, not a patch time (SA-14); a release stops when its image has a critical vulnerability that has a fix (SA-15) | **open** |
| 22 | Incident response staffed at all hours and tested, with notice to the customer inside the contract's period (SA-O8) | Supplier | The [runbook](../operations/runbook.md) and the alert rules that ship | **open** |
| 23 | Licence statement: which of the offered licences the supplier takes, and what it means for hosted use (SA-O9) | Supplier | The licence files in the repository | **open** |

Items 15 to 23 are the supplier's obligations in the [supplier assurance requirements](../spec/supplier-assurance.md)
(SA-O1 to SA-O9); some overlap an earlier item seen from the deployer's side (1, 4, 6 and 12), and both stay.

The [assurance mapping](assurance-mapping.md) lines these items up with ISO/IEC 27001, SOC 2 and national schemes
(WW-1.21).

Keep the evidence an assessor sees (reports, dates, who signed) with your own
records. The project cannot hold it for you.
