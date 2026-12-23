// "Today" as the service counts it (AU-145). The service refuses or accepts a date by the day in the deployment's time
// zone, which an administrator sets (`/api/settings/today-time-zone`), not by the day in UTC or on the reader's
// device. A page that checks or fills in a date by the service's day asks for it here.

/** What this module asks the service for: `PpmClient` has it. */
export interface DaySource {
  todayTimeZone(): Promise<{ today: string }>;
}

/** The day in UTC, which is the service's own default. */
const utcDay = (now: Date): string => now.toISOString().slice(0, 10);

/**
 * The deployment's date today, as `YYYY-MM-DD`. When the service does not say, the day in UTC: the service still
 * decides what it accepts, so a day that is wrong here costs a refusal and no more.
 */
export async function deploymentToday(
  source: DaySource,
  now: () => Date = () => new Date(),
): Promise<string> {
  try {
    const { today } = await source.todayTimeZone();
    if (/^\d{4}-\d{2}-\d{2}$/.test(today)) return today;
  } catch {
    // The day in UTC, below.
  }
  return utcDay(now());
}
