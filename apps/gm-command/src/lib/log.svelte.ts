/**
 * What is being written in the Session Log pane, on its way to the campaign's session record. The record is the only place
 * it is kept; this holds the last moments of typing and where the writer was.
 */
import { campaign } from "./campaign.svelte";
import { readJson, writeJson } from "./storage";

const PLACE_KEY = "cindrix.codex:log-place";
export interface LogPlace { /** Where the last letter was written. */ at: number; top: number; /** Reading something earlier; otherwise the pane opens at the writing line. */ reading?: boolean }
const WAIT_MS = 400;

class SessionLog {
  /** The session that is open in the pane, or "" for the newest. */
  picked = $state("");
  readonly item = $derived(campaign.value.sessions.find((s) => s.id === this.picked) ?? campaign.value.sessions.at(-1) ?? null);
  private waiting: { campaign: string; id: string; text: string } | null = null;
  private timer: ReturnType<typeof setTimeout> | undefined;

  /** The text as it is now, saved or not. */
  text(id: string) { return this.waiting?.id === id ? this.waiting.text : String(campaign.value.sessions.find((s) => s.id === id)?.summary ?? ""); }
  write(id: string, text: string) {
    if (this.waiting && this.waiting.id !== id) this.flush();
    this.waiting = { campaign: campaign.value.id, id, text };
    clearTimeout(this.timer);
    this.timer = setTimeout(() => this.flush(), WAIT_MS);
  }
  flush() {
    clearTimeout(this.timer);
    const w = this.waiting;
    this.waiting = null;
    if (w && w.campaign === campaign.value.id && campaign.value.sessions.some((s) => s.id === w.id)) campaign.edit("sessions", w.id, { summary: w.text });
  }
  place(id: string): LogPlace | null { const p = readJson<Record<string, LogPlace>>(PLACE_KEY)?.[id]; return p && typeof p.at === "number" ? p : null; }
  keepPlace(id: string, place: LogPlace) { const all = Object.entries(readJson<Record<string, LogPlace>>(PLACE_KEY) ?? {}).filter(([k]) => k !== id).slice(-49); writeJson(PLACE_KEY, { ...Object.fromEntries(all), [id]: place }); }
}
export const sessionLog = new SessionLog();
