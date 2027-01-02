/**
 * The campaign clock: a day number and a minute of that day. A calendar only says how that is written.
 * Nothing here knows the real time, and nothing moves the clock by itself.
 */
export interface Month { name: string; days: number }
export interface CalendarSystem {
  /** count: days are numbered. gregorian: the real-world calendar. custom: the game's own months and weekdays. */
  kind: "count" | "gregorian" | "custom";
  /** Hours in a day, each of 60 minutes. */
  hours: number;
  /** gregorian: the date of day 1, as YYYY-MM-DD. */
  start: string;
  months: Month[];
  weekdays: string[];
  /** custom: the date of day 1. Month, day and weekday count from 1. */
  from: { year: number; month: number; day: number; weekday: number };
}
export interface Calendar { /** The date in words. Written by the GM for a day count, worked out for a calendar. */ date: string; day: number; minute: number; system: CalendarSystem }

export const LAST_DAY = 999_999;
const whole = (v: unknown, min: number, max: number, or: number) => (typeof v === "number" && Number.isFinite(v) ? Math.min(max, Math.max(min, Math.floor(v))) : or);
const text = (v: unknown) => (typeof v === "string" ? v : "");
export const plainSystem = (): CalendarSystem => ({ kind: "count", hours: 24, start: "", months: [], weekdays: [], from: { year: 1, month: 1, day: 1, weekday: 1 } });
export const newCalendar = (): Calendar => ({ date: "", day: 1, minute: 8 * 60, system: plainSystem() });

export function normalizeSystem(raw: unknown): CalendarSystem {
  const r = (raw && typeof raw === "object" ? raw : {}) as Record<string, unknown>, f = (r.from && typeof r.from === "object" ? r.from : {}) as Record<string, unknown>;
  const months = (Array.isArray(r.months) ? r.months : []).slice(0, 60).map((m) => ({ name: text(m?.name), days: whole(m?.days, 1, 1000, 30) }));
  const start = /^\d{4}-\d{2}-\d{2}$/.test(text(r.start)) && Number.isFinite(Date.parse(text(r.start))) ? text(r.start) : "";
  const asked = r.kind === "gregorian" || r.kind === "custom" ? r.kind : "count";
  return {
    // A calendar that cannot name a day yet counts days.
    kind: (asked === "gregorian" && !start) || (asked === "custom" && !months.length) ? "count" : asked,
    hours: asked === "gregorian" ? 24 : whole(r.hours, 1, 1000, 24), start, months,
    weekdays: (Array.isArray(r.weekdays) ? r.weekdays : []).slice(0, 60).map(text).filter(Boolean),
    from: { year: whole(f.year, -999_999, 999_999, 1), month: whole(f.month, 1, Math.max(1, months.length), 1), day: whole(f.day, 1, 1000, 1), weekday: whole(f.weekday, 1, 60, 1) },
  };
}
export function normalizeCalendar(raw: unknown): Calendar {
  const r = (raw && typeof raw === "object" ? raw : {}) as Record<string, unknown>, system = normalizeSystem(r.system);
  return { date: text(r.date), day: whole(r.day, 1, LAST_DAY, 1), minute: whole(r.minute, 0, minutesPerDay(system) - 1, Math.min(8 * 60, minutesPerDay(system) - 1)), system };
}

export const minutesPerDay = (s: CalendarSystem) => s.hours * 60;
/** Minutes since the start of day 1. */
export const clockOf = (c: Pick<Calendar, "day" | "minute" | "system">) => (c.day - 1) * minutesPerDay(c.system) + c.minute;
export const timeText = (minute: number) => `${String(Math.floor(minute / 60)).padStart(2, "0")}:${String(minute % 60).padStart(2, "0")}`;

/** The date of a day in words, or "" where days are only counted. */
export function dateText(s: CalendarSystem, day: number): string {
  if (s.kind === "gregorian") {
    const d = new Date(`${s.start}T00:00:00Z`);
    d.setUTCDate(d.getUTCDate() + day - 1);
    return d.toLocaleDateString(undefined, { timeZone: "UTC", weekday: "short", day: "numeric", month: "long", year: "numeric" });
  }
  if (s.kind === "custom") {
    const year = s.months.reduce((n, m) => n + m.days, 0);
    let at = s.months.slice(0, s.from.month - 1).reduce((n, m) => n + m.days, 0) + s.from.day - 1 + day - 1;
    const years = Math.floor(at / year);
    at -= years * year;
    const month = s.months.find((m) => { if (at < m.days) return true; at -= m.days; return false; })!;
    const weekday = s.weekdays.length ? `${s.weekdays[(s.from.weekday - 1 + day - 1) % s.weekdays.length]}, ` : "";
    return `${weekday}${at + 1} ${month.name || "Month"} ${s.from.year + years}`;
  }
  return "";
}
/** The clock at another moment, with its date in words. It never goes before day 1. */
export function clockAt(c: Calendar, minutes: number): Calendar {
  const per = minutesPerDay(c.system), at = Math.min(LAST_DAY * per - 1, Math.max(0, Math.round(minutes)));
  const day = Math.floor(at / per) + 1;
  return { ...c, day, minute: at % per, date: c.system.kind === "count" ? c.date : dateText(c.system, day) };
}
/** Short, for the footer: "Day 12, 09:30" or the date. */
export const clockText = (c: Calendar) => `${c.system.kind === "count" ? [`Day ${c.day}`, c.date].filter(Boolean).join(" · ") : c.date || dateText(c.system, c.day)}, ${timeText(c.minute)}`;
