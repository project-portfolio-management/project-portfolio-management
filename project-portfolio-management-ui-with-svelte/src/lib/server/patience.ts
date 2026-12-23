// A time limit on a server-side call that the call cannot lose (AU-177).

/**
 * Run `work` for at most `ms` milliseconds; it is rejected when the time is up. The timer is held here and cleared
 * afterwards. `AbortSignal.timeout` alone is not enough: SvelteKit's `fetch` passes on `new Request(url, { signal })`, and
 * Node holds the signal of such a request so weakly that the garbage collector can take the limit away. The signal given
 * to `work` is aborted too, so that a request that still follows it ends.
 */
export async function within<T>(
  ms: number,
  work: (signal: AbortSignal) => Promise<T>,
): Promise<T> {
  const controller = new AbortController();
  let timer: ReturnType<typeof setTimeout> | undefined;
  const late = new Promise<never>((_, reject) => {
    timer = setTimeout(() => {
      const reason = new Error(`no answer within ${ms / 1000} seconds`);
      reject(reason);
      controller.abort(reason);
    }, ms);
  });
  try {
    return await Promise.race([work(controller.signal), late]);
  } finally {
    clearTimeout(timer);
  }
}
