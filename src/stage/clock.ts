// The big clock's text. Pure.

const DAYS = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"];
const MONTHS = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];

/** "2:30" and "Tue Nov 10": the hour on a twelve-hour dial, without AM or PM;
 * or, with `hours24`, "14:30", as Windows' own clock may count. */
export function clockText(now: Date, hours24 = false): { time: string; date: string } {
  const hour = hours24 ? String(now.getHours()).padStart(2, "0") : now.getHours() % 12 || 12;
  const minutes = String(now.getMinutes()).padStart(2, "0");
  return {
    time: `${hour}:${minutes}`,
    date: `${DAYS[now.getDay()]} ${MONTHS[now.getMonth()]} ${now.getDate()}`,
  };
}

/** Milliseconds until the minute changes. */
export function untilNextMinute(now: Date): number {
  return 60_000 - (now.getSeconds() * 1000 + now.getMilliseconds());
}
