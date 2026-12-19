// Where OpenID Connect sessions live (RG-12). Two stores behind one asynchronous interface:
//
// - `MemorySessionStore`: in this process. The default. One front-end replica, or several with
//   sticky sessions; a restart signs everyone out.
// - `RedisSessionStore`: in Redis, so any replica can serve any request, a restart signs nobody
//   out, and a session ends everywhere at once. Sessions hold the identity provider's tokens,
//   so use `rediss://` (TLS) and a password, and keep Redis off the public network.
//
// Which one is chosen by `OIDC_SESSION_STORE` (`memory` or `redis`) and `REDIS_URL`; see
// `session-store-instance.ts`.

import {
  OidcStore,
  REFRESH_LOCK_MS,
  buildSession,
  type LoginTransaction,
  type NewSession,
  type OidcSession,
  TX_TTL_MS,
} from "./oidc-session";
import { randomToken } from "./oidc";
import { RedisClient } from "./resp";

/** The right to refresh one session's tokens. */
export interface RefreshLock {
  /** Whether enough of it is left to ask the provider and store the answer before it lapses. */
  timeToSpend(): boolean;
  release(): Promise<void>;
}

export interface SessionStore {
  startTransaction(
    state: string,
    tx: Omit<LoginTransaction, "expiresAt">,
  ): Promise<void>;
  /** Take (and spend) the login transaction for `state`; `null` if unknown, spent or expired. */
  takeTransaction(state: string): Promise<LoginTransaction | null>;
  createSession(p: NewSession): Promise<OidcSession>;
  /** The live session for a cookie value (and mark it used), or `null`. Throws when the store cannot say. */
  get(id: string | null | undefined): Promise<OidcSession | null>;
  /**
   * Write refreshed tokens back, only over the token generation they were made from (`revision`; none
   * counts as 0). `false`: the session ended, or a newer generation is stored, and nothing was written.
   */
  save(session: OidcSession, overRevision: number): Promise<boolean>;
  delete(id: string | null | undefined): Promise<void>;
  /** End the session only if it still holds this token generation; `false` if it does not. */
  deleteIfUnchanged(id: string, revision: number): Promise<boolean>;
  /**
   * Take the right to refresh this session's tokens, among every replica that shares the store.
   * `null` while another holds it. It lapses after `REFRESH_LOCK_MS`.
   */
  lockRefresh(id: string): Promise<RefreshLock | null>;
  /** Whether this session id ended because it was idle; asking forgets it. */
  endedIdle(id: string | null | undefined): Promise<boolean>;
  /** Idle seconds before sign-out; `0` turns the idle timeout off. */
  setIdleSeconds(seconds: number): void;
}

/** The in-process store, as the asynchronous interface. */
export class MemorySessionStore implements SessionStore {
  constructor(private readonly inner: OidcStore = new OidcStore()) {}
  async startTransaction(
    state: string,
    tx: Omit<LoginTransaction, "expiresAt">,
  ): Promise<void> {
    this.inner.startTransaction(state, tx);
  }
  async takeTransaction(state: string): Promise<LoginTransaction | null> {
    return this.inner.takeTransaction(state);
  }
  async createSession(p: NewSession): Promise<OidcSession> {
    return this.inner.createSession(p);
  }
  async get(id: string | null | undefined): Promise<OidcSession | null> {
    return this.inner.get(id);
  }
  async save(session: OidcSession, overRevision: number): Promise<boolean> {
    return this.inner.replace(session, overRevision);
  }
  async delete(id: string | null | undefined): Promise<void> {
    this.inner.delete(id);
  }
  async deleteIfUnchanged(id: string, revision: number): Promise<boolean> {
    if (this.inner.revisionOf(id) !== revision) return false;
    this.inner.delete(id);
    return true;
  }
  async lockRefresh(): Promise<RefreshLock> {
    // One process holds these sessions, and `accessTokenFor` already shares one refresh inside it.
    return { timeToSpend: () => true, release: async () => {} };
  }
  async endedIdle(id: string | null | undefined): Promise<boolean> {
    return this.inner.endedIdle(id);
  }
  setIdleSeconds(seconds: number): void {
    this.inner.setIdleSeconds(seconds);
  }
}

/** Writes to Redis for "used" at most this often per session (the idle timeout is not that fine). */
const TOUCH_EVERY_MS = 10_000;
/**
 * The store's keys. With the deployment's name every one begins with it (SA-21), so a session of one deployment is
 * none in another that was given the same Redis. Without a name they are as they were before there was one.
 */
const keys = (deployment: string) => {
  const prefix = deployment ? `ppm:${deployment}:` : "ppm:";
  return {
    session: `${prefix}sess:`,
    seen: `${prefix}seen:`,
    tx: `${prefix}tx:`,
    idle: `${prefix}idle:`,
    rate: `${prefix}txrate:`,
    refresh: `${prefix}refresh:`,
  } as const;
};

/**
 * How much of it must be left when the refresh token is spent. The provider has 10 s of these
 * (`PROVIDER_TIMEOUT_MS`); the rest is for storing the answer over a slow or busy connection.
 */
const SPEND_NEEDS_MS = 20_000;

/**
 * Scripts, because Redis runs each as one step: between a separate read and write another replica
 * could store newer tokens. Each touches one key. A session without a `revision` is generation 0.
 */
export const SCRIPT = {
  /**
   * KEYS[1] lock; ARGV[1] the holder, ARGV[2] milliseconds. A plain SET would do, but a Redis user who
   * may not run scripts must fail here, before the refresh token is spent, and not when storing the new one.
   */
  lock: `if redis.call('SET', KEYS[1], ARGV[1], 'NX', 'PX', ARGV[2]) then return 1 end
return 0`,
  /** KEYS[1] session; ARGV[1] the new session, ARGV[2] the generation it replaces. */
  save: `local raw = redis.call('GET', KEYS[1])
if not raw or (cjson.decode(raw).revision or 0) ~= tonumber(ARGV[2]) then return 0 end
redis.call('SET', KEYS[1], ARGV[1], 'KEEPTTL')
return 1`,
  /** KEYS[1] session; ARGV[1] the generation it must still hold. */
  deleteIfUnchanged: `local raw = redis.call('GET', KEYS[1])
if not raw or (cjson.decode(raw).revision or 0) ~= tonumber(ARGV[1]) then return 0 end
return redis.call('DEL', KEYS[1])`,
  /** KEYS[1] lock; ARGV[1] the holder. A holder whose lock lapsed must not free the next one's. */
  unlock: `if redis.call('GET', KEYS[1]) ~= ARGV[1] then return 0 end
return redis.call('DEL', KEYS[1])`,
} as const;

/** Random identifiers made by `randomToken` (base64url). Anything else is not one of ours. */
const TOKEN = /^[A-Za-z0-9_-]{20,128}$/;

/**
 * Login transactions an unauthenticated visitor may start per minute, for the whole deployment. The
 * in-memory store caps its own size; Redis does not, so without this a loop on `/signin/oidc` could
 * fill it (each key lives ten minutes). Generous for real sign-ins (a morning rush of hundreds).
 */
export const MAX_LOGINS_PER_MINUTE = 600;

function parse<T>(raw: string): T | null {
  try {
    const v = JSON.parse(raw) as unknown;
    return v && typeof v === "object" ? (v as T) : null;
  } catch {
    return null;
  }
}

/** Sessions in Redis. */
export class RedisSessionStore implements SessionStore {
  private readonly key: ReturnType<typeof keys>;
  private idleMs = 0;

  constructor(
    private readonly redis: Pick<RedisClient, "command">,
    private readonly now: () => number = Date.now,
    deployment = "",
  ) {
    this.key = keys(deployment);
  }

  setIdleSeconds(seconds: number): void {
    this.idleMs = Math.max(0, seconds) * 1000;
  }

  async startTransaction(
    state: string,
    tx: Omit<LoginTransaction, "expiresAt">,
  ): Promise<void> {
    if (!TOKEN.test(state)) throw new Error("not a login state");
    const minute = Math.floor(this.now() / 60_000);
    const rateKey = this.key.rate + minute;
    const n = await this.redis.command("INCR", rateKey);
    if (n === 1) {
      await this.redis.command("EXPIRE", rateKey, 120);
    } else if (typeof n === "number" && n > MAX_LOGINS_PER_MINUTE) {
      // Heal an orphaned rate-limit key without a TTL (e.g., if a prior worker crashed between INCR and EXPIRE).
      const ttl = await this.redis.command("TTL", rateKey);
      if (ttl === -1) await this.redis.command("EXPIRE", rateKey, 120);
    }
    if (typeof n === "number" && n > MAX_LOGINS_PER_MINUTE)
      throw new Error("too many sign-ins started; try again in a minute");
    const full: LoginTransaction = { ...tx, expiresAt: this.now() + TX_TTL_MS };
    await this.redis.command(
      "SET",
      this.key.tx + state,
      JSON.stringify(full),
      "EX",
      Math.ceil(TX_TTL_MS / 1000),
    );
  }

  async takeTransaction(state: string): Promise<LoginTransaction | null> {
    if (!TOKEN.test(state)) return null;
    // GETDEL is atomic: two callbacks racing on one state cannot both win.
    const raw = await this.redis.command("GETDEL", this.key.tx + state);
    if (typeof raw !== "string") return null;
    const tx = parse<LoginTransaction>(raw);
    return tx && tx.expiresAt > this.now() ? tx : null;
  }

  async createSession(p: NewSession): Promise<OidcSession> {
    const session = buildSession(p, this.now());
    await this.redis.command(
      "SET",
      this.key.session + session.id,
      JSON.stringify(session),
      "EX",
      p.sessionSeconds,
    );
    return session;
  }

  /** Last uses that Redis would not store (full, or read-only), so that they do not read as idleness. */
  private readonly unsaved = new Map<string, number>();

  async get(id: string | null | undefined): Promise<OidcSession | null> {
    if (!id || !TOKEN.test(id)) return null;
    const raw = await this.redis.command("GET", this.key.session + id);
    if (typeof raw !== "string") return null;
    const s = parse<OidcSession>(raw);
    if (
      !s ||
      typeof s.expiresAt !== "number" ||
      typeof s.accessToken !== "string"
    ) {
      // Not a session we wrote: do not trust it, and do not keep it.
      try {
        await this.delete(id);
      } catch (e) {
        console.error(`session store delete failed: ${(e as Error).message}`);
      }
      return null;
    }
    const t = this.now();
    if (s.expiresAt <= t) {
      try {
        await this.delete(id);
      } catch (e) {
        console.error(
          `session store expiry delete failed: ${(e as Error).message}`,
        );
      }
      return null;
    }
    // Activity metadata lives in its own key (`seen`) so an idle touch never
    // overwrites refreshed tokens in the session's (PR-5).
    // Without it nobody can say whether the session sat idle, and an idle one is ended: so a failure is not swallowed.
    const seenRaw = await this.redis.command("GET", this.key.seen + id);
    if (typeof seenRaw === "string") {
      const seen = Number(seenRaw);
      if (Number.isFinite(seen) && seen > s.lastSeenAt) s.lastSeenAt = seen;
    }
    s.lastSeenAt = Math.max(s.lastSeenAt, this.unsaved.get(id) ?? 0);
    if (this.idleMs > 0 && t - s.lastSeenAt >= this.idleMs) {
      try {
        await this.delete(id);
        await this.redis.command("SET", this.key.idle + id, "1", "EX", 3600);
      } catch (e) {
        console.error(`session idle eviction failed: ${(e as Error).message}`);
      }
      return null;
    }
    if (t - s.lastSeenAt >= TOUCH_EVERY_MS) {
      s.lastSeenAt = t;
      const ttlSeconds = Math.max(1, Math.ceil((s.expiresAt - t) / 1000));
      try {
        await this.redis.command(
          "SET",
          this.key.seen + id,
          String(t),
          "EX",
          ttlSeconds,
        );
        this.unsaved.delete(id);
      } catch (e) {
        console.error(`session idle touch failed: ${(e as Error).message}`);
        for (const [other, seen] of this.unsaved)
          if (t - seen >= this.idleMs) this.unsaved.delete(other);
        this.unsaved.set(id, t);
      }
    }
    return s;
  }

  async save(session: OidcSession, overRevision: number): Promise<boolean> {
    if (!TOKEN.test(session.id)) throw new Error("not a session id");
    const done = await this.redis.command(
      "EVAL",
      SCRIPT.save,
      1,
      this.key.session + session.id,
      JSON.stringify(session),
      overRevision,
    );
    return done === 1;
  }

  async deleteIfUnchanged(id: string, revision: number): Promise<boolean> {
    if (!TOKEN.test(id)) return false;
    const done = await this.redis.command(
      "EVAL",
      SCRIPT.deleteIfUnchanged,
      1,
      this.key.session + id,
      revision,
    );
    if (done !== 1) return false;
    await this.redis.command("DEL", this.key.seen + id);
    return true;
  }

  async lockRefresh(id: string): Promise<RefreshLock | null> {
    if (!TOKEN.test(id)) throw new Error("not a session id");
    const key = this.key.refresh + id;
    const holder = randomToken(16);
    // Counted from before the command is sent: Redis starts later, so it never lapses sooner than this says.
    const spendBy = this.now() + REFRESH_LOCK_MS - SPEND_NEEDS_MS;
    const release = async () => {
      try {
        await this.redis.command("EVAL", SCRIPT.unlock, 1, key, holder);
      } catch (e) {
        // It lapses by itself.
        console.error(`session refresh unlock failed: ${(e as Error).message}`);
      }
    };
    let got;
    try {
      got = await this.redis.command(
        "EVAL",
        SCRIPT.lock,
        1,
        key,
        holder,
        REFRESH_LOCK_MS,
      );
    } catch (e) {
      // Redis may have taken it and only the reply was lost: do not leave it to nobody.
      await release();
      throw e;
    }
    return got === 1
      ? { timeToSpend: () => this.now() <= spendBy, release }
      : null;
  }

  async delete(id: string | null | undefined): Promise<void> {
    if (!id || !TOKEN.test(id)) return;
    await this.redis.command("DEL", this.key.session + id);
    await this.redis.command("DEL", this.key.seen + id);
  }

  async endedIdle(id: string | null | undefined): Promise<boolean> {
    if (!id || !TOKEN.test(id)) return false;
    try {
      return (
        typeof (await this.redis.command("GETDEL", this.key.idle + id)) ===
        "string"
      );
    } catch {
      return false;
    }
  }
}
