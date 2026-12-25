// Tracker import (T-28n): the words for a preview and its report. Pure and tested.

import type {
  ImportUnmapped,
  MspdiBatchAnswer,
  TrackerImportReport,
} from "#lib/api/ppm.js";
import { t, tn } from "./i18n.svelte.js";

export const SOURCE_LABEL = {
  get jira() {
    return t("l.import_view.jira_csv_export");
  },
  get asana() {
    return t("l.import_view.asana_csv_export");
  },
  get mspdi() {
    return t("l.import_view.microsoft_project_xml_file");
  },
} as const;

export type ImportSource = keyof typeof SOURCE_LABEL;

/** What the file picker offers for each source. */
export const SOURCE_ACCEPT: Record<ImportSource, string> = {
  jira: ".csv,text/csv",
  asana: ".csv,text/csv",
  mspdi: ".xml,application/xml,text/xml",
};

/** The one thing people get wrong with Microsoft Project: a .mpp file is not the XML export. */
export function mspdiHint(): string {
  return t("l.import_view.mspdi_hint");
}

/** What the unmapped kinds are called to a person. */
const WHAT: Record<string, string> = {
  get column() {
    return t("l.import_view.columns_not_imported");
  },
  get row() {
    return t("l.import_view.rows_skipped");
  },
  get link() {
    return t("l.import_view.links_not_imported");
  },
  get parent() {
    return t("l.import_view.parents_not_used");
  },
  get date() {
    return t("l.import_view.dates_not_understood");
  },
  get field() {
    return t("l.import_view.fields_shortened");
  },
  get task() {
    return t("l.import_view.tasks_skipped_or_shortened");
  },
  get duration() {
    return t("l.import_view.durations_changed");
  },
  get baseline() {
    return t("l.import_view.baselines_not_imported");
  },
  get status() {
    return t("l.import_view.status_notes");
  },
  get resource() {
    return t("l.import_view.resources_not_matched_to_people");
  },
  get cost() {
    return t("l.import_view.costs_not_imported");
  },
  get schedule() {
    return t("l.import_view.schedules_not_imported");
  },
  get constraint() {
    return t("l.import_view.constraints_not_imported");
  },
  get calendar() {
    return t("l.import_view.calendar_notes");
  },
};

/** Why one thing was left out: what it is about in the file, and the words. */
export interface UnmappedReason {
  about: string | null;
  text: string;
  /** The words are the service's own English. */
  fromService: boolean;
}

/** A parent the plan's own parents do not allow (AU-174). The service's other reasons stay its own. */
const PARENT_LOOP = /would put the task under itself/;

/** The unmapped list grouped by kind, kinds in a fixed order, each with its reasons. */
export function unmappedGroups(
  list: readonly ImportUnmapped[],
): { title: string; reasons: UnmappedReason[] }[] {
  const order = Object.keys(WHAT);
  const groups = new Map<string, UnmappedReason[]>();
  for (const u of list) {
    const loop = u.what === "parent" && PARENT_LOOP.test(u.reason);
    const reason: UnmappedReason = {
      about: u.key,
      text: loop ? t("l.import_view.parent_loop") : u.reason,
      fromService: !loop,
    };
    groups.set(u.what, [...(groups.get(u.what) ?? []), reason]);
  }
  return [...groups.entries()]
    .sort(
      ([a], [b]) => (order.indexOf(a) + 1 || 99) - (order.indexOf(b) + 1 || 99),
    )
    .map(([what, reasons]) => ({ title: WHAT[what] ?? what, reasons }));
}

const taskCount = (n: number): string => tn("l.import_view.task", n, { n });
const dependencyCount = (n: number): string =>
  tn("l.import_view.dependency", n, { n });

/** "Would create 3 tasks and update 2; 1 dependency." — or the same in the past tense. */
export function summaryText(r: TrackerImportReport): string {
  const verb = r.dry_run
    ? t("l.import_view.would_create")
    : t("l.import_view.created");
  const upd = r.dry_run
    ? t("l.import_view.word_update")
    : t("l.import_view.word_updated");
  const links = r.dry_run ? r.links_in_file : r.links_created;
  const tail = links > 0 ? `; ${dependencyCount(links)}` : "";
  return t("l.import_view.and", {
    verb,
    plural: taskCount(r.tasks_created),
    upd,
    tasks_updated: r.tasks_updated,
    tail,
  });
}

/**
 * A preview for a plan that does not exist yet holds only what is in the file (AU-11): say that, never that nothing
 * would be created.
 */
export function batchSummaryText(
  raw: Record<string, unknown>,
  r: TrackerImportReport,
): string {
  // Without outcome counts, the service has only read the file: it has no plan to compare it with.
  if (raw.tasks_created !== undefined) return summaryText(r);
  return t("l.import_view.in_the_file", {
    tasks: taskCount(r.items_in_file),
    links: dependencyCount(r.links_in_file),
  });
}

/** The label of the one primary button: preview first, then the import itself. */
export function actionLabel(report: TrackerImportReport | null): string {
  if (!report) return t("l.import_view.preview_the_import");
  const n = report.tasks_created + report.tasks_updated;
  return t("l.import_view.import", { plural: taskCount(n) });
}

/** A plan that a batch import made for a file. */
export type MadePlan = { pid: string; name: string };

/**
 * The plan each file already has after a batch import that did not finish, by position: the next try goes into it,
 * not into another new one (AU-112). Empty when everything finished.
 */
export function plansMade(a: MspdiBatchAnswer): (MadePlan | undefined)[] {
  if (a.dry_run || (a.failed_at === null && !a.job_error)) return [];
  return a.projects.map((p) =>
    p.plan_created && p.plan_pid
      ? { pid: p.plan_pid, name: p.project }
      : undefined,
  );
}

/**
 * How a chosen file is known again after it is mended: its name, with the project's name, id and creation date, each
 * read directly under the root, as a calendar has a name too. Two folders may each hold a `project.xml`, and MS Project
 * often writes the file's own name as the project's. Null when the file says nothing that tells it from another of the
 * same name: then no plan may be assumed.
 */
export function fileKey(f: { file: string; xml: string }): string | null {
  const root = new DOMParser().parseFromString(
    f.xml,
    "application/xml",
  ).documentElement;
  const says = (tag: string) =>
    [...(root?.children ?? [])]
      .find((e) => e.localName === tag)
      ?.textContent?.trim() ?? "";
  const name = says("Name") || says("Title");
  const made = [says("GUID"), says("CreationDate")];
  const stem = (s: string) =>
    s
      .replace(/^.*[\\/]/, "")
      .replace(/\.(mpp|xml|mspdi)$/i, "")
      .toLowerCase();
  if (
    made.every((m) => m === "") &&
    (name === "" || stem(name) === stem(f.file))
  )
    return null;
  return JSON.stringify([f.file, name, ...made]);
}

/**
 * The plans to remember after a live import, by `fileKey`, so that a mended file that is chosen again goes into its
 * plan: what was remembered, without the files of a job that finished, or with the plans of one that did not. Two files
 * with one key say nothing about which is which, so neither is remembered.
 */
export function rememberMade(
  before: ReadonlyMap<string, MadePlan>,
  keys: (string | null)[],
  a: MspdiBatchAnswer,
): Map<string, MadePlan> {
  const out = new Map(before);
  const made = plansMade(a);
  const finished = a.failed_at === null && !a.job_error;
  keys.forEach((key, i) => {
    if (key === null) return;
    const plan = made[i];
    if (finished || keys.indexOf(key) !== keys.lastIndexOf(key))
      out.delete(key);
    else if (plan) out.set(key, plan);
  });
  return out;
}
