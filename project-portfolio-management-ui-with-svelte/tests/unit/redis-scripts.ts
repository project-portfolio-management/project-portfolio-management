// What the session store's Lua scripts do, for the fake Redis of the unit tests. The scripts themselves
// run only in a real Redis: the tests under REDIS_TEST_URL (CI sets it).

import { SCRIPT } from "../../src/lib/server/session-store";

interface Keys {
  get(key: string): string | undefined;
  /** Set the value, to expire after `px` milliseconds; without `px` its expiry stays. */
  put(key: string, value: string, px?: number): void;
  del(key: string): void;
}

export function runScript(kv: Keys, args: string[]): number {
  const [script, , key, ...argv] = args as [
    string,
    string,
    string,
    ...string[],
  ];
  const raw = kv.get(key);
  if (script === SCRIPT.lock) {
    if (raw !== undefined) return 0;
    kv.put(key, argv[0]!, Number(argv[1]));
    return 1;
  }
  if (raw === undefined) return 0;
  const revision = () =>
    (JSON.parse(raw) as { revision?: number }).revision ?? 0;
  switch (script) {
    case SCRIPT.save:
      if (revision() !== Number(argv[1])) return 0;
      kv.put(key, argv[0]!);
      return 1;
    case SCRIPT.deleteIfUnchanged:
      if (revision() !== Number(argv[0])) return 0;
      kv.del(key);
      return 1;
    case SCRIPT.unlock:
      if (raw !== argv[0]) return 0;
      kv.del(key);
      return 1;
    default:
      throw new Error("a script the fake does not know");
  }
}
