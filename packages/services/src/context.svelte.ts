/** What the user is working in: a rules library, a game profile, a campaign and a session, and their choices. */
import type { Diagnostic, GameProfile, ModuleDefinition } from "@cindrix/contracts";
import { type Configuration, configure, type LayerId, type LayerValues, moduleSetting, moduleSettings, problemWith, type Setting } from "./configuration";

export const CONTEXT_KEY = "cindrix.codex:context";
const VERSION = 1;

interface Saved {
  version: number;
  /** Profile chosen for each library. */
  profiles: Record<string, string>;
  /** Choices of each campaign, by library, because the same module id may mean something else in another game. */
  campaigns: Record<string, Choices>;
  session: { campaign: string; library: string; startedAt: string; values: Record<string, unknown> } | null;
}
export interface ContextLibrary { id: string; title: string; modules: ModuleDefinition[]; profiles: GameProfile[] }

/** Values of settings, by library. */
export type Choices = Record<string, Record<string, unknown>>;
const empty = (): Saved => ({ version: VERSION, profiles: {}, campaigns: {}, session: null });
const isObject = (v: unknown): v is Record<string, unknown> => !!v && typeof v === "object" && !Array.isArray(v);

export class WorkContext {
  library = $state.raw<ContextLibrary | null>(null);
  campaign = $state("");
  private saved = $state.raw<Saved>(empty());
  /** Set when the saved choices cannot be used. They are then left alone, not replaced. */
  problem = $state.raw<Diagnostic | null>(null);

  constructor(private readonly storage: Pick<Storage, "getItem" | "setItem"> | null) {
    let raw: string | null = null;
    try {
      raw = storage?.getItem(CONTEXT_KEY) ?? null;
      if (raw === null) return;
      const s = JSON.parse(raw) as Saved;
      if (!isObject(s) || typeof s.version !== "number") throw new Error("it is not a list of choices");
      if (s.version > VERSION) throw new Error("it was saved by a newer Codex");
      if (!isObject(s.profiles) || !isObject(s.campaigns) || !(s.session === null || (isObject(s.session) && isObject(s.session.values)))) throw new Error("parts are missing");
      this.saved = s;
    } catch (e) {
      this.problem = { code: "context.unusable", severity: "warning", message: `Your saved module and profile choices could not be used: ${(e as Error).message}. They were left unchanged, and changes made now are not kept.` };
    }
  }
  /** Told when a campaign's own choices change, so that they can also be kept with the campaign. */
  onChoices: ((campaign: string, choices: Choices) => void) | null = null;
  choicesOf(campaign: string): Choices { return this.saved.campaigns[campaign] ?? {}; }
  /** Take over the choices that came with a campaign. */
  adopt(campaign: string, choices: unknown) {
    if (!campaign || !isObject(choices) || !Object.values(choices).every(isObject)) return;
    if (JSON.stringify(choices) !== JSON.stringify(this.choicesOf(campaign))) this.save({ ...this.saved, campaigns: { ...this.saved.campaigns, [campaign]: choices as Choices } });
  }
  private save(next: Saved): boolean {
    this.saved = next;
    if (this.problem?.code === "context.unusable") return false;
    try { this.storage?.setItem(CONTEXT_KEY, JSON.stringify(next)); this.problem = null; return true; }
    catch (e) { this.problem = { code: "context.not-saved", severity: "error", message: `Your choice works now but could not be saved: ${(e as Error).message}` }; return false; }
  }

  readonly profile = $derived.by(() => {
    const l = this.library;
    if (!l?.profiles.length) return null;
    return l.profiles.find((p) => p.id === this.saved.profiles[l.id]) ?? l.profiles.find((p) => p.status === "playable") ?? null;
  });
  readonly settings = $derived<Setting[]>(this.library ? moduleSettings(this.library.modules, this.library.profiles.length ? (this.profile ?? { modules: {} }) : null) : []);
  readonly inSession = $derived(!!this.saved.session && this.saved.session.campaign === this.campaign && this.saved.session.library === this.library?.id);
  readonly values = $derived<LayerValues>({
    campaign: (this.library && this.saved.campaigns[this.campaign]?.[this.library.id]) || {},
    session: this.inSession ? this.saved.session!.values : {},
  });
  readonly configuration = $derived<Configuration>(configure(this.settings, this.values));
  /** Modules in use, or null when no library is open. */
  readonly modules = $derived(this.library ? this.library.modules.filter((m) => this.configuration.settings.get(moduleSetting(m.id))?.value === true).map((m) => m.id) : null);

  setProfile(id: string) {
    const l = this.library;
    if (l?.profiles.some((p) => p.id === id)) this.save({ ...this.saved, profiles: { ...this.saved.profiles, [l.id]: id } });
  }
  /** Set a value for the campaign or this session. Undefined removes it, so the layer below shows again. */
  set(layer: Extract<LayerId, "campaign" | "session">, id: string, value: unknown): string | undefined {
    const l = this.library, s = this.settings.find((x) => x.id === id);
    if (!l || !s) return "Nothing here uses that setting.";
    if (!s.changeableBy.includes(layer)) return `"${s.title}" cannot be changed here.`;
    const problem = value === undefined ? undefined : problemWith(s, value);
    if (problem) return `"${s.title}" ${problem}.`;
    const change = (old: Record<string, unknown>) => { const { [id]: _, ...rest } = old; return value === undefined ? rest : { ...rest, [id]: value }; };
    if (layer === "session") {
      if (!this.inSession) return "Start a session first.";
      this.save({ ...this.saved, session: { ...this.saved.session!, values: change(this.saved.session!.values) } });
    } else {
      const own = this.saved.campaigns[this.campaign] ?? {};
      this.save({ ...this.saved, campaigns: { ...this.saved.campaigns, [this.campaign]: { ...own, [l.id]: change(own[l.id] ?? {}) } } });
      this.onChoices?.(this.campaign, this.choicesOf(this.campaign));
    }
  }
  startSession(now = new Date().toISOString()) {
    if (this.library) this.save({ ...this.saved, session: { campaign: this.campaign, library: this.library.id, startedAt: now, values: {} } });
  }
  /** Session choices end with the session. */
  endSession() { this.save({ ...this.saved, session: null }); }
}
