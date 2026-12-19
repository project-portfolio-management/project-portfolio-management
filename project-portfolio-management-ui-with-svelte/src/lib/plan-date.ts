// The forms a plan's start and target date take, as the service checks them (AU-29): a year, a month or a day.

/** Whether the service takes `text` as a plan date; blank is no date. */
export function planDate(text: string): boolean {
  const value = text.trim();
  if (value === "") return true;
  const m = /^(\d{4})(?:-(\d{2})(?:-(\d{2}))?)?$/.exec(value);
  if (!m) return false;
  const [year, month, day] = [m[1], m[2] ?? "01", m[3] ?? "01"];
  const at = new Date(`${year}-${month}-${day}T00:00:00Z`);
  // A day the month does not have is refused by some engines and moved on by others.
  return (
    !Number.isNaN(at.getTime()) &&
    at.toISOString().slice(0, 10) === `${year}-${month}-${day}`
  );
}
