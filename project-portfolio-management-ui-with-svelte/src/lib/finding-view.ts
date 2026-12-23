// What a conformance or segregation-of-duties finding is about (`/compliance`, `/auditor`), in the reader's language. The service's
// own sentence for the rule is English and is not shown; everything else it sends with a finding is.
import { enumLabel } from "./enum-labels.js";
import { t } from "./i18n.svelte.js";
import { formatDate } from "./locale-format.js";

const text = (v: unknown): string | null =>
  typeof v === "string" && v !== "" ? v : null;
/** The first part of an id, as the audit trail shows it. */
const short = (id: string) => `${id.slice(0, 8)}…`;

/** The decision on a proposal. The service sends it only inside its sentence, as the audit action (`proposal_approved`). */
const decisionIn = (detail: unknown): string | null =>
  /`proposal_(approved|rejected|promoted)`/.exec(text(detail) ?? "")?.[1] ??
  null;

/** The plan, record, gate, decision, date and person a finding names, in one line. */
export function findingAbout(r: Record<string, unknown>): string {
  const item = r.item as { name?: string } | null | undefined;
  const proposal = text(r.proposal_pid);
  const decision = proposal && decisionIn(r.detail);
  const [main, duplicate] = [text(r.main_pid), text(r.duplicate_pid)];
  const gate = text(r.gate);
  const review = text(r.review_pid);
  const reviewDate = text(r.review_date);
  const parts = [
    text(item?.name) ?? text(r.title),
    proposal && t("p.findings.proposal", { id: short(proposal) }),
    decision &&
      t("p.findings.decision", {
        decision: enumLabel("proposal_status", decision),
      }),
    main &&
      duplicate &&
      t("p.findings.merged", {
        duplicate: short(duplicate),
        main: short(main),
      }),
    gate && t("p.findings.gate", { gate: enumLabel("pk_gate", gate) }),
    review && t("p.findings.review", { id: short(review) }),
    reviewDate && t("p.findings.review_date", { date: formatDate(reviewDate) }),
    text(r.actor),
  ];
  return parts.filter(Boolean).join(" · ") || "—";
}
