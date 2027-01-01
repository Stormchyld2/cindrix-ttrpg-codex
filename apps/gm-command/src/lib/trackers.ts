/**
 * Countdowns and progress. Each tracker lives in one time domain and only that domain moves it:
 * rounds by the round of an encounter, game by the campaign clock, real by real time, manual by the GM.
 * The end of a tracker is told and has no other effect.
 */
export type Domain = "round" | "game" | "real" | "manual";
export const UNITS = {
  round: { domain: "round", label: "Rounds", one: "round", many: "rounds", size: 1 },
  "game-minute": { domain: "game", label: "In-game minutes", one: "minute", many: "minutes", size: 1 },
  "game-hour": { domain: "game", label: "In-game hours", one: "hour", many: "hours", size: 60 },
  "game-day": { domain: "game", label: "In-game days", one: "day", many: "days", size: 1440 },
  "real-second": { domain: "real", label: "Real seconds", one: "second", many: "seconds", size: 1 },
  "real-minute": { domain: "real", label: "Real minutes", one: "minute", many: "minutes", size: 60 },
  "real-hour": { domain: "real", label: "Real hours", one: "hour", many: "hours", size: 3600 },
  step: { domain: "manual", label: "Progress steps", one: "step", many: "steps", size: 1 },
} as const;
export type Unit = keyof typeof UNITS;
export const DOMAIN_LABEL: Record<Domain, string> = { round: "Rounds", game: "In-game time", real: "Real time", manual: "Progress" };

export interface Tracker {
  id: string; name: string; unit: Unit;
  /** In the domain's own measure: rounds, campaign minutes, real seconds or steps. */
  total: number; done: number;
  running: boolean;
  /** Real time only: when it last started, in milliseconds. 0 while it stands still. */
  since: number;
  /** Rounds only: the encounter whose rounds count, or "" for any. */
  encounterId: string;
  notes: string;
  /** What happens when it ends, in the GM's words. It is shown, never done. */
  event: string;
  notify: "alert" | "quiet";
  /** Real time only: what closing the program does. */
  closed: "pause" | "run";
  /** Its end was told. */
  expired: boolean;
  /** Where its length comes from, when a rule gave it. */
  source: string;
}
export const domainOf = (t: Pick<Tracker, "unit">): Domain => UNITS[t.unit].domain;
const text = (v: unknown) => (typeof v === "string" ? v : "");
const amount = (v: unknown, or: number) => (typeof v === "number" && Number.isFinite(v) && v >= 0 ? Math.min(v, 1e9) : or);
const uid = () => Math.random().toString(36).slice(2, 10);

export function normalizeTracker(raw: unknown): Tracker {
  const r = (raw && typeof raw === "object" ? raw : {}) as Record<string, unknown>;
  const unit = typeof r.unit === "string" && Object.hasOwn(UNITS, r.unit) ? (r.unit as Unit) : "step";
  const real = UNITS[unit].domain === "real", total = Math.max(1, amount(r.total, 1));
  const since = real && r.running === true && typeof r.since === "number" && r.since > 0 ? r.since : 0;
  return {
    id: text(r.id) || uid(), name: text(r.name), unit, total, done: Math.min(total, amount(r.done, 0)), running: r.running === true && (!real || since > 0), since,
    encounterId: unit === "round" ? text(r.encounterId) : "", notes: text(r.notes), event: text(r.event), notify: r.notify === "quiet" ? "quiet" : "alert", closed: r.closed === "run" ? "run" : "pause", expired: r.expired === true, source: text(r.source),
  };
}
/** A length the GM typed, in the domain's own measure. A day is as long as the campaign's days. */
export const sizeOf = (unit: Unit, dayMinutes: number) => (unit === "game-day" ? dayMinutes : UNITS[unit].size);

/** How far it is now. Only a running real-time tracker depends on the moment. */
export const doneAt = (t: Tracker, now: number) => Math.min(t.total, t.done + (t.since ? Math.max(0, now - t.since) / 1000 : 0));
export const ended = (t: Tracker, now: number) => doneAt(t, now) >= t.total;
export const leftAt = (t: Tracker, now: number) => t.total - doneAt(t, now);

/** Set how far it is. One that is set back before its end can be told again. */
export function setDone(t: Tracker, done: number, now: number): Tracker {
  const d = Math.min(t.total, Math.max(0, done));
  return { ...t, done: d, since: t.since ? now : 0, expired: t.expired && d >= t.total };
}
export function pause(t: Tracker, now: number): Tracker { return { ...t, done: doneAt(t, now), since: 0, running: false }; }
export function resume(t: Tracker, now: number): Tracker { return { ...t, running: true, since: domainOf(t) === "real" ? now : 0 }; }
export function reset(t: Tracker, now: number): Tracker { return { ...setDone({ ...t, since: 0 }, 0, now), expired: false, since: t.running && domainOf(t) === "real" ? now : 0 }; }

/** Move every running tracker of a domain. Going back in time takes the same way back. */
export function moved(list: Tracker[], domain: "round" | "game", by: number, encounterId = ""): Tracker[] {
  if (!by) return list;
  return list.map((t) => (t.running && domainOf(t) === domain && (domain === "game" || !t.encounterId || t.encounterId === encounterId) ? setDone(t, t.done + by, 0) : t));
}
/** What the program's own closing did to real-time trackers, given the last moment it is known to have run. */
export function reopened(list: Tracker[], lastSeen: number): Tracker[] {
  return list.map((t) => (t.since && t.closed === "pause" ? { ...t, done: doneAt(t, Math.max(t.since, lastSeen)), since: 0, running: false } : t));
}

const two = (n: number) => String(n).padStart(2, "0");
/** An amount in words: "3 rounds", "2 h 30 min", "4:05". */
export function amountText(domain: Domain, n: number, dayMinutes = 1440): string {
  if (domain === "round" || domain === "manual") { const w = Math.ceil(n), u = UNITS[domain === "round" ? "round" : "step"]; return `${w} ${w === 1 ? u.one : u.many}`; }
  if (domain === "real") { const s = Math.ceil(n); return s >= 3600 ? `${Math.floor(s / 3600)}:${two(Math.floor((s % 3600) / 60))}:${two(s % 60)}` : `${Math.floor(s / 60)}:${two(s % 60)}`; }
  const m = Math.ceil(n), d = Math.floor(m / dayMinutes), h = Math.floor((m % dayMinutes) / 60), rest = (m % dayMinutes) % 60;
  return [d && `${d} d`, h && `${h} h`, rest && `${rest} min`].filter(Boolean).join(" ") || "0 min";
}
/** The nearest end in each domain. Domains are never compared with each other. */
export function nextEnds(list: Tracker[], now: number, dayMinutes = 1440): { domain: Domain; left: number; text: string; tracker: Tracker }[] {
  return (["round", "real", "game", "manual"] as const).flatMap((domain) => {
    const open = list.filter((t) => domainOf(t) === domain && t.running && !ended(t, now));
    if (!open.length) return [];
    const tracker = open.reduce((a, b) => (leftAt(b, now) < leftAt(a, now) ? b : a)), left = leftAt(tracker, now);
    return [{ domain, left, tracker, text: `${amountText(domain, left, dayMinutes)}${domain === "game" ? " in-game" : ""}` }];
  });
}
