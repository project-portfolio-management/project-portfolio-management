// Why a scenario cannot be chosen (`/scenarios`, AU-139). The service names each constraint a scenario breaks in an English
// sentence that holds amounts in minor units and record ids. The three it writes are said in the reader's language, with the
// money and the plan's name; a sentence this page does not know stays the service's and is marked as English.
import { money } from "./api/ppm.js";
import { t } from "./i18n.svelte.js";

const CAP = /^budget cap exceeded: (-?\d+) > (-?\d+) (\S+) \(minor units\)$/;
const DELETED = /^member (\S+) is missing: it was deleted$/;
const LEFT_OUT = /^must-include member (\S+) is missing$/;

/** The words for one broken constraint; a member without a name in `names` is shown by the start of its id. Only a draft can still be committed, so only a
 * draft is told that it cannot. */
export function violationWords(
  sentence: string,
  names: ReadonlyMap<string, string>,
  { draft }: { draft: boolean } = { draft: true },
): { text: string; fromService: boolean } {
  const name = (pid: string) => names.get(pid) ?? `#${pid.slice(0, 8)}`;
  const said = (text: string) => ({ text, fromService: false });
  const cap = CAP.exec(sentence);
  if (cap)
    return said(
      t("p.frontier.broken_cap", {
        total: money(Number(cap[1]), cap[3]!),
        cap: money(Number(cap[2]), cap[3]!),
      }),
    );
  const gone = DELETED.exec(sentence);
  if (gone)
    return said(
      t(
        draft ? "p.frontier.member_deleted" : "p.frontier.member_deleted_since",
        { name: name(gone[1]!) },
      ),
    );
  const out = LEFT_OUT.exec(sentence);
  if (out)
    return said(t("p.frontier.must_include_missing", { name: name(out[1]!) }));
  return { text: sentence, fromService: true };
}

/** The ids typed for a scenario's members, apart by spaces or commas, and those among them named more than once (an id is
 * the same in capitals): such a member would count twice, so the page asks for it once (AU-202). */
export function memberList(text: string): { pids: string[]; twice: string[] } {
  const pids = text.split(/[\s,]+/).filter(Boolean);
  const seen = new Set<string>();
  const twice = new Set<string>();
  for (const pid of pids.map((p) => p.toLowerCase()))
    if (seen.has(pid)) twice.add(pid);
    else seen.add(pid);
  return { pids, twice: [...twice] };
}
