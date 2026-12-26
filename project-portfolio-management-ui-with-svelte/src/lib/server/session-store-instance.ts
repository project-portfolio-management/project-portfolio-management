// The session store this process uses, chosen from the environment (RG-12).

import * as env from "$app/env/private";
import { RedisClient } from "./resp";
import { readEnvOrFile } from "./secret-file";
import {
  MemorySessionStore,
  RedisSessionStore,
  type SessionStore,
} from "./session-store";

/** A deployment's name, by the service's rule (`deployment_id::is_valid`). */
const NAME = /^[a-z][a-z0-9-]{0,62}$/;

let chosen: SessionStore | null = null;

/** `memory` (default) or `redis` with `REDIS_URL`. A misconfiguration stops the server at start. */
export function sessions(): SessionStore {
  if (chosen) return chosen;
  const kind = (env.OIDC_SESSION_STORE ?? "").trim().toLowerCase() || "memory";
  if (kind === "memory") {
    chosen = new MemorySessionStore();
  } else if (kind === "redis") {
    const url = readEnvOrFile(
      env.REDIS_URL,
      env.REDIS_URL_FILE,
      "REDIS_URL",
      "REDIS_URL_FILE",
    );
    if (!url)
      throw new Error(
        "OIDC_SESSION_STORE=redis needs REDIS_URL or REDIS_URL_FILE",
      );
    if (
      url.startsWith("redis://") &&
      !/@(localhost|127\.0\.0\.1|\[::1\])([:/]|$)|\/\/(localhost|127\.0\.0\.1|\[::1\])([:/]|$)/.test(
        url,
      )
    ) {
      console.warn(
        "REDIS_URL is not TLS (redis://) and not local: sessions hold identity-provider tokens; prefer rediss://",
      );
    }
    const deployment = (env.PPM_DEPLOYMENT_ID ?? "").trim();
    if (!deployment) {
      console.warn(
        "PPM_DEPLOYMENT_ID is not set: the keys of these sessions do not say whose they are, so no other deployment may use this Redis",
      );
    } else if (!NAME.test(deployment)) {
      throw new Error(
        "PPM_DEPLOYMENT_ID must be 1 to 63 lowercase letters, digits and hyphens, starting with a letter",
      );
    }
    chosen = new RedisSessionStore(
      new RedisClient({ url }),
      Date.now,
      deployment,
    );
  } else {
    throw new Error(
      `OIDC_SESSION_STORE must be memory or redis, not ${JSON.stringify(kind)}`,
    );
  }
  return chosen;
}
