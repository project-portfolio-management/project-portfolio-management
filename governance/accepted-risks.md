# Accepted risks

One list of what the project owner has knowingly accepted, so that a buyer's security lead reads one page, not six documents.
A row is here only if it rests on a decision that exists and can be opened. A risk nobody has decided on is not accepted: it is
an [open question](../spec/16-open-questions.md), and it stays there. Accepting a new risk means adding the decision first, then
the row (RE-23; the idea is DHCW's accepted-risk register, [lesson 21](../spec/lessons/dhcw-roadmaps/index.md)).

Risks to individuals, with their measures and residual gaps, are in the [DPIA](dpia.md) section 5, not here. The service's own
security rules are in the [information security policy](security-policy.md).

| # | What is accepted | What bounds it | Decision |
|---|---|---|---|
| AR-1 | **No SAML 2.0 sign-in.** An identity provider that offers only SAML cannot sign people in directly. | A broker the deployer runs, such as a Keycloak realm, turns SAML into OIDC; nothing SAML is built in the service. Revisit when a customer needs SAML and cannot broker it. | [OQ-16](../spec/16-open-questions.md), SA-D2, owner, 2026-11-21 |
| AR-2 | **Accounts, multi-factor authentication and leavers are the identity provider's.** The service does not enforce MFA, cannot see whether it was used, and a leaver's token works until it expires or the provider revokes it. | Tokens are short-lived and verified on every request; the roles reach the service only through an explicit map; the deployer's duties are listed in the [supplier-assurance responsibilities table](../spec/supplier-assurance.md). | Stated scope, [security policy](security-policy.md) section 2.2; **no dated owner decision**, so the date is a gap |
| AR-3 | **A public roadmap reader can be turned on** and shows roadmap text to anyone. | Off by default; reads only roadmaps a person published from plans that are neither private nor marked; a whitelisted set of fields that names no person; a census test in front of it. | [OQ-14](../spec/16-open-questions.md), owner, 2026-11-15; DPIA risk 17 is not changed by it |
| AR-4 | **No role claimed under the EU Cyber Resilience Act.** | Nothing commercial is planned; revisit with legal advice before any commercial offer. | [OQ-13](../spec/16-open-questions.md), 2026-11-05 |
| AR-5 | **Bundled assessment templates are unreviewed drafts** that touch legal wording; no reviewer is named. | They are marked unreviewed, as translations are. | [OQ-12](../spec/16-open-questions.md), PE-D5, 2026-11-05 |
| AR-6 | **Translations are machine-written until a speaker reviews them.** | Each is listed in [governance/welsh-translation-review.csv](welsh-translation-review.csv) and its per-language review file; none is called reviewed. | AGENTS.md rule 5; **no dated owner decision**, so the date is a gap |
| AR-7 | **RUSTSEC-2026-0620: `curve25519-dalek` computes a wrong scalar multiplication on its AVX-512 backend.** | Applies only to a build with a nightly cfg or `target_feature=+avx512*`; this project builds on stable and sets neither. On 2026-12-27 the service and fuzz locks moved to 4.1.4, whose release notes report a backport. RustSec still flags that version. The other copy is 5.1.1. Review the exception in `deny.toml` when the advisory changes or by 2027-03-01. | Proposed by the delivering agent on 2026-12-01 after CI failed on it; **confirmed by the owner on 2026-12-01**; review by 2027-03-01 |
| AR-8 | **GHSA-h395-gr6q-cpjc: `jsonwebtoken` 9.3.1 skips the check of a time claim that has the wrong JSON type.** | `jsonwebtoken` stays pinned until it is bumped with the OIDC code (AGENTS.md; the fix is 10.3.0). `src/auth/oidc.rs` refuses a token whose `exp`, `nbf` or `iat` is not a number (unit-tested), and a token must be signed by the configured issuer first. Ignored in `governance/vulnerability-exceptions.toml` until 2027-03-01. | Proposed by the delivering agent on 2026-12-01 after the OSV scan reported it; **the owner has not confirmed**, so the date is a gap |

## Not accepted, still open

How much history of a plan is kept (OQ-17: today the audit records the act, not the previous value) and the recommendations register (OQ-18) are [open questions](../spec/16-open-questions.md), not accepted risks. (OQ-22 was decided yes on 2026-11-29 and built as `RE-22`.)

## Not covered

Risks a deployment accepts for itself (hosting, backups, who is an administrator) are the deployer's; this list is the project's.
The two rows marked as a gap need the owner to confirm or date them.
