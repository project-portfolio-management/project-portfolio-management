// Wrapper over ApiClient for the unified `/api/plans` endpoints.

import { API_BASE_URL } from "#lib/config.js";
import { ApiClient } from "./client";
import type { Page, PageRequest } from "./client";
import type {
  MergeRecordRow,
  MergeRequest,
  MergeResponse,
  Plan,
  PlanRef,
  ScoredRef,
} from "./types";

/** How many pages of 500 {@link PlanRepository.list} reads before it stops. */
export const PLAN_LIST_PAGES = 20;
/** What {@link PlanRepository.list} returns: `incomplete` when it stopped while the service said more followed. */
export type PlanList = PlanRef[] & { incomplete?: boolean };

/** Add a plan found by searching to a selector's list, if the list did not hold it (AU-50). */
export function keepPlan(plans: PlanList | null, plan: PlanRef): void {
  if (plans && !plans.some((p) => p.pid === plan.pid)) plans.push(plan);
}

/**
 * Facade over {@link ApiClient} mapping each Portfolio Service REST
 * endpoint to a typed method. The service exposes ONE recursive
 * collection — `/api/plans` — so CRUD, matching, listing, and merge all
 * operate over that single collection (any plan may contain any other
 * plan via `parent_ref`). The single source of endpoint paths for the UI.
 */
export class PlanRepository {
  /**
   * @param http The underlying client (carries base URL, fetch, auth).
   */
  constructor(private readonly http: ApiClient) {}

  /**
   * Convenience constructor wiring an {@link ApiClient} at the configured
   * {@link API_BASE_URL}.
   * @param fetchFn Optional `fetch` override (e.g. SvelteKit's `load` fetch).
   * @returns A repository ready to call the live service.
   */
  static withFetch(fetchFn?: typeof fetch): PlanRepository {
    return new PlanRepository(
      new ApiClient({ baseUrl: API_BASE_URL, fetch: fetchFn }),
    );
  }

  /** The base path for the plans collection. */
  private base(): string {
    return `/api/plans`;
  }

  /**
   * Every active plan, for selectors and name lookups: `GET /api/plans` and then the service's next links, up to
   * {@link PLAN_LIST_PAGES} pages (AU-12). A later page that fails (the service refuses a cursor too far down the
   * list) leaves the plans already read, marked incomplete.
   * @param parentRef Optional parent plan pid to roll up only that
   *   plan's direct children (`?parent=`).
   * @returns Lightweight `{pid, name}` refs for the list page.
   */
  async list(parentRef?: string): Promise<PlanList> {
    const first = await this.listPage({ limit: 500 }, parentRef);
    const read = await this.http.followPagesPartly(first, PLAN_LIST_PAGES);
    const out: PlanList = read.items;
    if (read.incomplete) out.incomplete = true;
    return out;
  }

  /**
   * `GET /api/plans?limit=[&parent=]` — one page, and whether more follow.
   *
   * There is no total: it would count plans the caller may not see. Pass
   * the page's `next` to {@link ApiClient.getPage} for the rest.
   * @param page The page size; omitted leaves the service's default.
   */
  listPage(page: PageRequest = {}, parentRef?: string): Promise<Page<PlanRef>> {
    const suffix = parentRef ? `?parent=${encodeURIComponent(parentRef)}` : "";
    return this.http.getPage<PlanRef>(`${this.base()}${suffix}`, page);
  }

  /**
   * The first page of a search, and whether the service says more follow (it can send fewer than a full page, even
   * none, and still say so: hits the caller may not see are skipped).
   * @param q Whole words to search for.
   */
  searchPage(q: string): Promise<Page<PlanRef>> {
    return this.http.getPage<PlanRef>(
      `${this.base()}/search?q=${encodeURIComponent(q)}`,
    );
  }

  /**
   * Word search. `GET /api/plans/search?q=`.
   * @param q Whole words to search for (names, identifiers, keywords, tags and more).
   * @returns The first page of matching refs.
   */
  search(q: string): Promise<PlanRef[]> {
    return this.http.get<PlanRef[]>(
      `${this.base()}/search?q=${encodeURIComponent(q)}`,
    );
  }

  /**
   * Fetch one full plan by persistent id. `GET /api/plans/{pid}`.
   * @param pid Persistent id (URL-encoded into the path).
   * @returns The full {@link Plan} record.
   */
  get(pid: string): Promise<Plan> {
    return this.http.get<Plan>(`${this.base()}/${encodeURIComponent(pid)}`);
  }

  /** One full plan with its `ETag`, to send back with {@link update} (RE-43). */
  async getTagged(pid: string): Promise<{ plan: Plan; etag: string | null }> {
    let etag: string | null = null;
    const plan = await this.http.get<Plan>(
      `${this.base()}/${encodeURIComponent(pid)}`,
      { onResponse: (r) => (etag = r.headers.get("etag")) },
    );
    return { plan, etag };
  }

  /**
   * Create a plan. `POST /api/plans`.
   * @param record The plan payload (matcher `Plan` shape).
   * @returns The created `{pid, name}` ref.
   */
  create(record: Plan): Promise<PlanRef> {
    return this.http.post<PlanRef>(this.base(), { body: record });
  }

  /**
   * Replace a plan. `PUT /api/plans/{pid}`.
   * @param pid Persistent id (URL-encoded into the path).
   * @param record The full replacement payload.
   * @param etag The tag of the plan as it was read: with one, a plan changed since is refused with `412` (RE-43).
   * @returns The updated `{pid, name}` ref.
   */
  update(
    pid: string,
    record: Plan,
    etag: string | null = null,
  ): Promise<PlanRef> {
    return this.http.put<PlanRef>(`${this.base()}/${encodeURIComponent(pid)}`, {
      body: record,
      ...(etag === null ? {} : { headers: { "if-match": etag } }),
    });
  }

  /**
   * Soft-delete a plan. `DELETE /api/plans/{pid}`. The service returns an
   * empty body, hence `void`.
   * @param pid Persistent id (URL-encoded into the path).
   */
  remove(pid: string): Promise<void> {
    return this.http.delete(`${this.base()}/${encodeURIComponent(pid)}`);
  }

  /**
   * Match a query against the stored plans.
   * `POST /api/plans/check-duplicates`.
   * @param query A plan payload to score against existing records.
   * @returns Scored candidate refs (score + confidence + match flag).
   */
  checkDuplicates(query: Plan): Promise<ScoredRef[]> {
    return this.http.post<ScoredRef[]>(`${this.base()}/check-duplicates`, {
      body: query,
    });
  }

  /**
   * Merge a confirmed duplicate into a surviving plan.
   * `POST /api/plans/merge`.
   *
   * Destructive: the duplicate is soft-deleted and its data folded into
   * the survivor. The response carries the merged survivor itself, not a
   * merge-record wrapper — the history row is read back separately via
   * {@link recentMerges}.
   *
   * @param request The `{main_pid, duplicate_pid, reason?}` body.
   * @returns The merge result `{main_pid, duplicate_pid, main}`.
   */
  merge(request: MergeRequest): Promise<MergeResponse> {
    return this.http.post<MergeResponse>(`${this.base()}/merge`, {
      body: request,
    });
  }

  /**
   * Recent merge-history rows, newest first (service cap: 100).
   * `GET /api/plans/merges/recent`.
   * @returns The raw `merge_records` rows.
   */
  recentMerges(): Promise<MergeRecordRow[]> {
    return this.http.get<MergeRecordRow[]>(`${this.base()}/merges/recent`);
  }
}
