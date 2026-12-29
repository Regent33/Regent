// A cron line, "30 7 * * 1-5": minute, hour, day of the month, month, weekday, by
// this computer's clock. The engine counts the same way (regent-cron,
// domain/cron_line.rs); here it only says beforehand when that will be.
const MONTHS = ['', 'jan', 'feb', 'mar', 'apr', 'may', 'jun', 'jul', 'aug', 'sep', 'oct', 'nov', 'dec'];
const WEEKDAYS = ['sun', 'mon', 'tue', 'wed', 'thu', 'fri', 'sat'];
/** The longest wait there is: a 29 February over a year like 2100. */
const HORIZON_DAYS = 8 * 366;

/** `*`, `5`, `1-5`, a step like `0/15`, `9,17` and names, within `low` to `high`. */
function allowed(field: string, low: number, high: number, names: readonly string[] = []): Set<number> | undefined {
  const number = (text: string) => {
    const named = names.indexOf(text.toLowerCase());
    return named >= 0 && text !== '' ? named : /^\d+$/.test(text) ? Number(text) : Number.NaN;
  };
  const all = new Set<number>();
  for (const part of field.split(',')) {
    const [range = '', step, extra] = part.split('/');
    const [first = '', last, more] = range.split('-');
    const from = range === '*' ? low : number(first);
    const to = range === '*' ? high : last !== undefined ? number(last) : step !== undefined ? high : from;
    const by = step === undefined ? 1 : /^\d+$/.test(step) ? Number(step) : 0;
    if (extra !== undefined || more !== undefined || by < 1 || !(from >= low && to <= high && from <= to)) return undefined;
    for (let n = from; n <= to; n += by) all.add(n);
  }
  return all;
}

/** The first time after `now`. None: nobody can read the line, or it never comes. */
export function nextByLine(line: string, now: Date): Date | undefined {
  const fields = line.trim().split(/\s+/);
  const [minute = '', hour = '', day = '', month = '', weekday = ''] = fields;
  const [minutes, hours, days, months, weekdays] = [
    allowed(minute, 0, 59),
    allowed(hour, 0, 23),
    allowed(day, 1, 31),
    allowed(month, 1, 12, MONTHS),
    allowed(weekday, 0, 7, WEEKDAYS),
  ];
  if (fields.length !== 5 || !minutes || !hours || !days || !months || !weekdays) return undefined;
  if (weekdays.has(7)) weekdays.add(0);
  const either = !day.startsWith('*') && !weekday.startsWith('*');
  for (let ahead = 0; ahead <= HORIZON_DAYS; ahead += 1) {
    const at = new Date(now.getFullYear(), now.getMonth(), now.getDate() + ahead);
    const [ofMonth, ofWeek] = [days.has(at.getDate()), weekdays.has(at.getDay())];
    if (!months.has(at.getMonth() + 1) || !(either ? ofMonth || ofWeek : ofMonth && ofWeek)) continue;
    for (let i = 0; i < 24 * 60; i += 1) {
      const [h, m] = [Math.floor(i / 60), i % 60];
      if (!hours.has(h) || !minutes.has(m)) continue;
      const then = new Date(at.getFullYear(), at.getMonth(), at.getDate(), h, m);
      // The hour daylight saving skips: that day has no such time.
      if (then > now && then.getHours() === h) return then;
    }
  }
  return undefined;
}
