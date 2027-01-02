/**
 * What time it is, three times over: the session timer, the real clock and the campaign clock. They never touch each other.
 * One beat a second drives what is shown, the end of countdowns and the record of when the program last ran.
 */
import { notices } from "@cindrix/services";
import { campaign } from "./campaign.svelte";
import { weeklyJobs } from "./missions.svelte";
import { readJson, writeJson } from "./storage";
import { clockOf, minutesPerDay } from "./time";
import { ended, reopened } from "./trackers";

const TIMER_KEY = "blackbox-gm-command:session-timer";
/** When this program last ran with a campaign open, by campaign. Real-time countdowns stop there when it closes. */
export const SEEN_KEY = "cindrix.codex:last-seen";

class Clock {
  now = $state(Date.now());
  private known = "";
  private beats = 0;
  /** Ends told since the GM last looked. The footer shows them. */
  fresh = $state.raw<string[]>([]);

  start() {
    this.beat();
    const id = setInterval(() => this.beat(), 1000);
    return () => clearInterval(id);
  }
  beat(now = Date.now()) {
    this.now = now;
    const c = campaign.value;
    if (c.id !== this.known) {
      this.known = c.id;
      this.fresh = [];
      // A real-time countdown that was running when the program closed stands still at the last second the program ran.
      if (c.trackers.some((t) => t.since && t.closed === "pause")) campaign.update({ trackers: reopened(c.trackers, readJson<Record<string, number>>(SEEN_KEY)?.[c.id] ?? 0) });
    }
    if (this.beats++ % 5 === 0 || campaign.value.trackers.some((t) => t.since)) { const seen = Object.entries(readJson<Record<string, number>>(SEEN_KEY) ?? {}).filter(([id]) => id !== c.id).slice(-49); writeJson(SEEN_KEY, { ...Object.fromEntries(seen), [c.id]: now }); }
    this.tell(now);
  }
  private tell(now: number) {
    const over = campaign.value.trackers.filter((t) => !t.expired && ended(t, now));
    if (!over.length) return;
    campaign.update({ trackers: campaign.value.trackers.map((t) => (over.includes(t) ? { ...t, done: t.total, since: 0, running: false, expired: true } : t)) });
    for (const t of over) {
      if (t.notify === "quiet") continue;
      this.fresh = [...this.fresh.filter((x) => x !== t.id), t.id];
      notices.add({ id: `tracker-${t.id}`, level: "warning", text: `${t.name || "A countdown"} has ended.`, ...(t.event ? { detail: t.event } : {}) });
    }
  }
  seen() { this.fresh = []; }
}
export const clock = new Clock();

/** Move the campaign clock. New days bring what waits for them. */
export function moveClock(minutes: number) { campaign.setClock(clockOf(campaign.value.calendar) + minutes); weeklyJobs(); clock.beat(); }
export function setDay(day: number) { const c = campaign.value.calendar; campaign.setClock((day - 1) * minutesPerDay(c.system) + c.minute); weeklyJobs(); clock.beat(); }
export function nextRound(encounterId: string) { const e = campaign.value.encounters.find((x) => x.id === encounterId); if (e) campaign.editEncounter(e.id, { round: e.round + 1 }); clock.beat(); }

class SessionTimer {
  private saved = readJson<{ elapsed: number; startedAt: number | null }>(TIMER_KEY);
  elapsed = $state(this.saved?.elapsed ?? 0);
  startedAt = $state<number | null>(this.saved?.startedAt ?? null);
  readonly running = $derived(this.startedAt !== null);
  readonly total = $derived(this.elapsed + (this.startedAt ? Math.max(0, clock.now - this.startedAt) : 0));
  private keep() { clock.now = Date.now(); writeJson(TIMER_KEY, { elapsed: this.elapsed, startedAt: this.startedAt }); }
  toggle() {
    if (this.startedAt) { this.elapsed += Date.now() - this.startedAt; this.startedAt = null; } else this.startedAt = Date.now();
    this.keep();
  }
  reset() { this.elapsed = 0; this.startedAt = this.running ? Date.now() : null; this.keep(); }
}
export const session = new SessionTimer();
export function timerText(ms: number) { const s = Math.floor(ms / 1000), two = (n: number) => String(n).padStart(2, "0"); return `${Math.floor(s / 3600)}:${two(Math.floor((s % 3600) / 60))}:${two(s % 60)}`; }
