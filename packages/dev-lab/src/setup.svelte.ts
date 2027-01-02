/** What is being tried: a mechanic, who uses it, the choices, and values changed on the sheets. Shared by the test screens. */
import type { DevLab } from "./devLab.svelte";
import type { Json, Setup } from "./client";

export class Trial {
  mechanic = $state("");
  actor = $state("");
  target = $state("");
  params = $state<Record<string, string>>({});
  /** "lead.base" to the text typed for it. Empty means the sheet's own value. */
  changed = $state<Record<string, string>>({});

  private readonly lab: DevLab;
  constructor(lab: DevLab) { this.lab = lab; }
  get list() { return this.lab.mechanics?.mechanics ?? []; }
  get sheets() { return this.lab.mechanics?.sheets ?? []; }
  /** Until one is picked, the rule with the most choices to try. */
  readonly rule = $derived(this.list.find((m) => m.id === this.mechanic) ?? [...this.list].sort((a, b) => +!!a.stopped - +!!b.stopped || b.params.length - a.params.length)[0] ?? null);
  readonly who = $derived(this.sheets.find((s) => s.id === this.actor) ?? this.sheets[0] ?? null);
  readonly whom = $derived(this.rule?.needs_target ? (this.sheets.find((s) => s.id === this.target && s.id !== this.who?.id) ?? this.sheets.find((s) => s.id !== this.who?.id) ?? null) : null);

  static value(text: string, was: Json): Json {
    const t = text.trim();
    if (typeof was === "number") { const n = Number(t.replace("−", "-")); if (t === "" || !Number.isFinite(n)) throw new Error(`"${text}" is not a number.`); return n; }
    if (typeof was === "boolean") return t === "true";
    return t;
  }
  setup(): Setup {
    if (!this.rule || !this.who) throw new Error("There is nothing to try: the open rules have no mechanic that can run, or there is no character sheet.");
    const sheets: Setup["sheets"] = {};
    for (const s of [this.who, ...(this.whom ? [this.whom] : [])]) {
      for (const [k, was] of Object.entries(s.values)) {
        const text = this.changed[`${s.id}.${k}`];
        if (text !== undefined && text !== "") (sheets[s.id] ??= {})[k] = Trial.value(text, was);
      }
    }
    const params: Record<string, string> = {};
    for (const p of this.rule.params) { const v = this.params[`${this.rule.id}.${p.name}`]; if (v !== undefined && v !== "") params[p.name] = v; }
    return { request: { mechanic: this.rule.id, actor: this.who.id, target: this.whom?.id ?? "", params }, sheets };
  }
}
