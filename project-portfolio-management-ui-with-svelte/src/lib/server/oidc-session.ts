// Server-side storage for OIDC logins (HD-12): the in-flight login transactions
// (state, nonce, PKCE verifier) and the signed-in sessions (tokens). The browser
// holds only an opaque, random, httpOnly cookie id; the tokens stay here.
//
// One process, in memory. That is deliberate for now: a restart signs everyone
// out (they sign in again with one click), and with several front-end replicas a
// shared store (or sticky sessions) is required — stated in the operations guide.
// Pure and clock-injectable, so it is unit-tested without a server.

import {
  OidcError,
  fetchJwks,
  discover,
  randomToken,
  refreshTokens,
  type IdTokenClaims,
  type Jwk,
  type OidcConfig,
  type ProviderMetadata,
} from "./oidc";

import type { RefreshLock, SessionStore } from "./session-store";

type FetchFn = typeof fetch;

// The browser cookies' names and attributes (`__Host-`, Secure, httpOnly, or the one opt-in local exception) are decided by
// `cookie-policy.ts` and read through `cookie-config.ts` (RE-32).

/** How long a login may take between redirect and callback. */
export const TX_TTL_MS = 10 * 60 * 1000;

/** A login in flight. Single use. */
export interface LoginTransaction {
  nonce: string;
  verifier: string;
  returnTo: string;
  redirectUri: string;
  /** The reader's UI locale, for the redirect back with an error. */
  locale: string;
  expiresAt: number;
}

/** A signed-in session. Server-side only. */
export interface OidcSession {
  id: string;
  accessToken: string;
  refreshToken?: string;
  idToken?: string;
  /** When the access token expires, in ms since the epoch. */
  accessExpiresAt: number;
  /** The session's hard end, in ms since the epoch. */
  expiresAt: number;
  /** When the session was last used, in ms since the epoch (for the idle timeout). */
  lastSeenAt: number;
  /** Monotonic token-generation counter incremented on every refresh (PR-5). */
  revision?: number;
  user: { sub: string; name: string; email?: string; roles: string[] };
}

/** The display name of the person behind a set of ID-token claims. */
export function displayName(c: IdTokenClaims): string {
  return c.name || c.preferred_username || c.email || c.sub;
}

/** What a new session is made from. */
export interface NewSession {
  accessToken: string;
  refreshToken?: string;
  idToken?: string;
  expiresInSeconds?: number;
  sessionSeconds: number;
  claims: IdTokenClaims;
}

/** A new session as of `t` (ms since the epoch): a random id, the tokens, the person. */
export function buildSession(p: NewSession, t: number): OidcSession {
  return {
    id: randomToken(32),
    accessToken: p.accessToken,
    refreshToken: p.refreshToken,
    idToken: p.idToken,
    accessExpiresAt: t + (p.expiresInSeconds ?? 300) * 1000,
    expiresAt: t + p.sessionSeconds * 1000,
    lastSeenAt: t,
    user: {
      sub: p.claims.sub,
      name: displayName(p.claims),
      email: p.claims.email,
      roles: Array.isArray(p.claims.roles) ? p.claims.roles : [],
    },
  };
}

export class OidcStore {
  private sessions = new Map<string, OidcSession>();
  private transactions = new Map<string, LoginTransaction>();
  /** Sessions that ended because they sat idle (remembered briefly, to tell the person why). */
  private idleEnded = new Set<string>();
  private idleMs: number;

  constructor(
    private readonly now: () => number = Date.now,
    private readonly maxEntries = 10_000,
    idleSeconds = 0,
  ) {
    this.idleMs = idleSeconds * 1000;
  }

  /** Sign a session out after this many idle seconds; `0` turns the idle timeout off (RG-2). */
  setIdleSeconds(seconds: number): void {
    this.idleMs = Math.max(0, seconds) * 1000;
  }

  /** Whether this session id ended because it was idle; asking forgets it. */
  endedIdle(id: string | null | undefined): boolean {
    return id ? this.idleEnded.delete(id) : false;
  }

  private sweep(): void {
    const t = this.now();
    for (const [k, v] of this.transactions)
      if (v.expiresAt <= t) this.transactions.delete(k);
    for (const [k, v] of this.sessions)
      if (v.expiresAt <= t) this.sessions.delete(k);
    for (const map of [this.sessions, this.transactions] as Map<
      string,
      unknown
    >[]) {
      // Bounded memory: drop the oldest (insertion order) beyond the cap.
      while (map.size > this.maxEntries)
        map.delete(map.keys().next().value as string);
    }
  }

  /** Remember a login in flight under its `state`. */
  startTransaction(
    state: string,
    tx: Omit<LoginTransaction, "expiresAt">,
  ): void {
    this.transactions.set(state, { ...tx, expiresAt: this.now() + TX_TTL_MS });
    this.sweep(); // after the insert, so the cap holds exactly
  }

  /** Take (and forget) the transaction for `state`; `null` if unknown or expired. */
  takeTransaction(state: string): LoginTransaction | null {
    const tx = this.transactions.get(state);
    this.transactions.delete(state);
    if (!tx || tx.expiresAt <= this.now()) return null;
    return tx;
  }

  /** Create a session; returns it (its `id` goes in the cookie). */
  createSession(p: NewSession): OidcSession {
    const session = buildSession(p, this.now());
    this.sessions.set(session.id, session);
    this.sweep(); // after the insert, so the cap holds exactly
    return session;
  }

  /** The live session for a cookie value, or `null`. */
  get(id: string | null | undefined): OidcSession | null {
    if (!id) return null;
    const s = this.sessions.get(id);
    if (!s) return null;
    const t = this.now();
    if (s.expiresAt <= t) {
      this.sessions.delete(id);
      return null;
    }
    if (this.idleMs > 0 && t - s.lastSeenAt >= this.idleMs) {
      this.sessions.delete(id);
      this.idleEnded.add(id);
      while (this.idleEnded.size > 1000)
        this.idleEnded.delete(this.idleEnded.values().next().value as string);
      return null;
    }
    s.lastSeenAt = t;
    return s;
  }

  delete(id: string | null | undefined): void {
    if (id) this.sessions.delete(id);
  }

  /** The token generation stored for this session, or `null` if it has ended. */
  revisionOf(id: string): number | null {
    const s = this.sessions.get(id);
    return s ? (s.revision ?? 0) : null;
  }

  /** Put new tokens in the stored session, if it still holds generation `overRevision`. */
  replace(session: OidcSession, overRevision: number): boolean {
    const s = this.sessions.get(session.id);
    if (!s || (s.revision ?? 0) !== overRevision) return false;
    syncSession(s, session);
    return true;
  }

  get size(): number {
    return this.sessions.size;
  }
}

/** The process-wide store. */
export const oidcStore = new OidcStore();

/** Refresh a little before the access token expires. */
const REFRESH_MARGIN_MS = 30_000;

/**
 * Single-flight in-process refresh promises keyed by session id (PR-5).
 * Simultaneous near-expiry proxy requests share one IdP refresh call so rotating
 * refresh tokens are never spent twice or invalidated by a racing sibling.
 */
const inFlightRefreshes = new Map<string, Promise<string | null>>();

function syncSession(target: OidcSession, source: OidcSession): void {
  target.accessToken = source.accessToken;
  target.refreshToken = source.refreshToken;
  target.idToken = source.idToken;
  target.accessExpiresAt = source.accessExpiresAt;
  target.revision = source.revision;
}

/**
 * How long one replica may hold the right to refresh a session. As long as the margin, so that when a
 * replica dies holding it, the right is free again at about the time the old token expires.
 */
export const REFRESH_LOCK_MS = 30_000;
/** How long storing new tokens is tried again: what a refresh leaves of the lock after the provider's 10 s. */
const REFRESH_STORE_MS = 8_000;
/** How often a replica looks again while another one refreshes. */
const REFRESH_POLL_MS = 100;
/** How long a request waits for a refresh before it uses the old token, while that still works. */
const REFRESH_PATIENCE_MS = 2_000;
/** How long a replica looks: past the end of a lock that nobody gives back. */
const REFRESH_WAIT_MS = REFRESH_LOCK_MS + 2_000;

/**
 * A usable access token for the session, refreshing it when it is about to
 * expire. Simultaneous callers for the same session share one refresh, also
 * across the replicas that share the store, because a provider that rotates
 * refresh tokens takes each only once. What a refresh writes or ends is the
 * token generation it started from, never a newer one, and a session that was
 * signed out meanwhile stays ended (PR-5). `null`: the session has ended. It
 * throws, and keeps the session, when the provider or the store cannot answer
 * for now and the old token has expired (PR-10).
 */
export async function accessTokenFor(
  store: SessionStore,
  session: OidcSession,
  deps: {
    fetchFn: FetchFn;
    cfg: OidcConfig;
    /** Asked for only when a refresh is needed: a token that works needs no provider. */
    meta: () => Promise<ProviderMetadata>;
    now?: () => number;
  },
): Promise<string | null> {
  const nowFn = deps.now ?? Date.now;
  const fresh = (s: OidcSession) =>
    s.accessExpiresAt - REFRESH_MARGIN_MS > nowFn();
  if (fresh(session)) return session.accessToken;
  // A token newer than this request's will do until it expires: some live no longer than the margin.
  const seen = session.revision ?? 0;
  const usable = (s: OidcSession) =>
    fresh(s) || ((s.revision ?? 0) > seen && s.accessExpiresAt > nowFn());

  /** What `run` gives, or the old token if that still works when patience ends; `run` then goes on for the next request. */
  const soon = async (run: Promise<string | null>): Promise<string | null> => {
    const old = session.accessToken;
    const expires = session.accessExpiresAt;
    let timer;
    const patience = new Promise<"late">((r) => {
      timer = setTimeout(() => r("late"), REFRESH_PATIENCE_MS);
    });
    const first = await Promise.race([run, patience]);
    clearTimeout(timer);
    if (first !== "late") return first;
    return expires > nowFn() ? old : run;
  };

  const existing = inFlightRefreshes.get(session.id);
  if (existing) return soon(existing);

  /** The token that is stored now. */
  const stored = async (): Promise<string | null> => {
    const latest = await store.get(session.id);
    if (!latest) return null;
    if (latest.accessExpiresAt <= nowFn())
      throw new Error("the session's tokens could not be refreshed in time");
    syncSession(session, latest);
    return latest.accessToken;
  };

  const refresh = async (
    lock: RefreshLock,
    known: ProviderMetadata | null,
  ): Promise<string | null> => {
    // Read again: the person may have signed out, or another replica refreshed before the lock was free.
    const current = await store.get(session.id);
    if (!current) return null;
    if (usable(current)) {
      syncSession(session, current);
      return current.accessToken;
    }
    const revision = current.revision ?? 0;
    if (!current.refreshToken) {
      await store.deleteIfUnchanged(session.id, revision);
      return null;
    }
    const meta = known ?? (await deps.meta());
    // Slow so far: another replica could take the lock before the answer is stored. A later request tries again.
    if (!lock.timeToSpend()) return stored();
    let t;
    try {
      t = await refreshTokens(
        deps.fetchFn,
        meta,
        deps.cfg,
        current.refreshToken,
      );
    } catch (e) {
      if (!(e instanceof OidcError && e.refused)) throw e;
      return (await store.deleteIfUnchanged(session.id, revision))
        ? null
        : stored();
    }
    const next: OidcSession = {
      ...current,
      accessToken: t.access_token,
      refreshToken: t.refresh_token || current.refreshToken,
      accessExpiresAt: nowFn() + Math.max(1, t.expires_in ?? 300) * 1000,
      revision: revision + 1,
    };
    // The provider has taken the old refresh token, so the new one is all there is: try for as long as the
    // lock is sure to last. If a try that failed was stored after all, the next changes nothing and `stored` finds it.
    const until = Date.now() + REFRESH_STORE_MS;
    let saved: boolean | undefined;
    while (saved === undefined) {
      try {
        saved = await store.save(next, revision);
      } catch (e) {
        if (Date.now() >= until) throw e;
        await new Promise((r) => setTimeout(r, REFRESH_POLL_MS));
      }
    }
    if (!saved) return stored();
    syncSession(session, next);
    return next.accessToken;
  };

  const renew = async (): Promise<string | null> => {
    // Before the lock, which is not for waiting on this. Without a refresh token the provider has nothing to say.
    const meta = session.refreshToken ? await deps.meta() : null;
    const started = Date.now();
    for (;;) {
      const lock = await store.lockRefresh(session.id);
      if (lock) {
        try {
          return await refresh(lock, meta);
        } finally {
          await lock.release();
        }
      }
      await new Promise((r) => setTimeout(r, REFRESH_POLL_MS));
      const latest = await store.get(session.id);
      if (!latest) return null;
      if (usable(latest)) {
        syncSession(session, latest);
        return latest.accessToken;
      }
      if (Date.now() - started >= REFRESH_WAIT_MS) return stored();
    }
  };

  const run = renew().catch((e: unknown) => {
    if (session.accessExpiresAt > nowFn()) return session.accessToken;
    throw e;
  });

  inFlightRefreshes.set(session.id, run);
  const done = () => {
    if (inFlightRefreshes.get(session.id) === run)
      inFlightRefreshes.delete(session.id);
  };
  // Also when nobody waits for it any more.
  run.then(done, done);
  return soon(run);
}

/** Provider metadata and keys, cached for ten minutes (keys re-read on demand). */
const CACHE_MS = 10 * 60 * 1000;
let metaCache: { issuer: string; at: number; meta: ProviderMetadata } | null =
  null;
let keyCache: { uri: string; at: number; keys: Jwk[] } | null = null;

export async function providerMetadata(
  fetchFn: FetchFn,
  issuer: string,
  now = Date.now(),
): Promise<ProviderMetadata> {
  if (
    metaCache &&
    metaCache.issuer === issuer &&
    now - metaCache.at < CACHE_MS
  ) {
    return metaCache.meta;
  }
  const meta = await discover(fetchFn, issuer);
  metaCache = { issuer, at: now, meta };
  return meta;
}

/** The signing keys; `refresh` forces a re-read (a key rotated since the cache). */
export async function signingKeys(
  fetchFn: FetchFn,
  meta: ProviderMetadata,
  refresh = false,
  now = Date.now(),
): Promise<Jwk[]> {
  if (
    !refresh &&
    keyCache &&
    keyCache.uri === meta.jwks_uri &&
    now - keyCache.at < CACHE_MS
  ) {
    return keyCache.keys;
  }
  const keys = await fetchJwks(fetchFn, meta);
  keyCache = { uri: meta.jwks_uri, at: now, keys };
  return keys;
}

/** For tests: forget the caches. */
export function resetOidcCaches(): void {
  metaCache = null;
  keyCache = null;
}

export { OidcError };
