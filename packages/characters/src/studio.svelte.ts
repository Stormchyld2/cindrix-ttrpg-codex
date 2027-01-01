/** The characters of the open campaign and the rules they are made by. */
import type { VaultClient } from "@cindrix/library-ui";
import { blank, type Character, type Kind, newId, normalize, type Uses, work } from "./character";
import { type Options, optionsOf, optionsPage } from "./options";
import { readSystem, type System, WANTED } from "./system";

/** Where the characters are kept, and the vaults their rules come from. Given by the program. */
export interface Host {
  vaults: VaultClient | null;
  /** The open library, and the open campaign's own folder. */
  library(): { id: string; title: string; version: string } | null;
  campaign(): { id: string; name: string } | null;
  uses(): Uses;
  read(): unknown;
  write(list: Character[]): void;
  loadOptions(): Promise<{ text: string; hash: string }>;
  saveOptions(text: string, hash: string): Promise<string>;
}
const reason = (e: unknown) => String((e as { message?: unknown } | null)?.message ?? e);

export class CharacterStudio {
  list = $state<Character[]>([]);
  openId = $state("");
  /** Being made or changed, rather than read. */
  editing = $state(false);
  system = $state.raw<System | null>(null);
  problem = $state("");
  loading = $state(false);
  private turn = 0;
  readonly current = $derived(this.list.find((c) => c.id === this.openId) ?? null);
  readonly worked = $derived.by(() => (this.system && this.current ? work(this.system, this.current, this.host.uses()) : null));
  /** Whether the open rules can make a character at all. */
  readonly ready = $derived(!!this.system && this.system.attributes.length > 0 && this.system.skills.length > 0 && this.system.shares.length > 0 && this.system.before > 0);

  constructor(readonly host: Host) { this.reload(); }

  /** Read the characters again, after the campaign changed. */
  reload() {
    const v = this.host.read();
    this.list = Array.isArray(v) ? v.map(normalize).filter((c) => c !== null) : [];
    if (!this.current) { this.openId = ""; this.editing = false; }
  }
  /** Read the rules again. Called when the library, the campaign or a file of either changes. */
  async refresh() {
    const turn = ++this.turn, { vaults } = this.host, library = this.host.library(), campaign = this.host.campaign();
    if (!vaults || !library) { this.system = null; return; }
    this.loading = !this.system;
    try {
      const [a, b] = await Promise.all([vaults.tables(library.id, WANTED), campaign ? vaults.tables(campaign.id, WANTED) : []]);
      if (turn !== this.turn) return;
      let system = readSystem(a, b);
      if (system.attributes.length) {
        // Ready creatures have a column for each attribute, so their table can only be asked for now.
        const wanted = [["Template", ...system.attributes.map((x) => x.id)]];
        const more = await Promise.all([vaults.tables(library.id, wanted), campaign ? vaults.tables(campaign.id, wanted) : []]);
        if (turn !== this.turn) return;
        if (more.some((x) => x.length)) system = readSystem([...a, ...more[0]], [...b, ...more[1]]);
      }
      this.system = system;
      this.problem = "";
    } catch (e) { if (turn === this.turn) { this.problem = reason(e); this.system = null; } }
    finally { if (turn === this.turn) this.loading = false; }
  }

  private save() { this.host.write($state.snapshot(this.list) as Character[]); }
  change(id: string, patch: Partial<Character>) {
    const c = this.list.find((x) => x.id === id);
    if (!c) return;
    Object.assign(c, patch, { changed: new Date().toISOString() });
    this.save();
  }
  /** Save after the open character was changed in place. */
  touched() { if (this.current) this.change(this.current.id, {}); }
  create(kind: Kind) {
    if (!this.system) return;
    const l = this.host.library();
    const c: Character = { ...blank(this.system, kind), rules: l ? [l.title, l.version].filter(Boolean).join(", ") : "", funds: this.system.options["starting funds"] ?? "" };
    this.list = [...this.list, c];
    this.openId = c.id; this.editing = true;
    this.save();
  }
  /** Put goods on a character's list, or take them off. Nothing is taken that is not there. */
  carry(id: string, changes: { name: string; by: number; kg: number }[]) {
    const c = this.list.find((x) => x.id === id);
    if (!c) throw new Error("The character is no longer here.");
    const items = ($state.snapshot(c.items) as Character["items"]).map((i) => ({ ...i })), same = (a: string, b: string) => a.trim().toLowerCase() === b.trim().toLowerCase();
    for (const x of changes) {
      if (x.by > 0) { const was = items.find((i) => same(i.name, x.name) && !i.owner); if (was) was.quantity += x.by; else items.push({ id: newId(), name: x.name, quantity: x.by, kg: x.kg, owner: "", note: "" }); continue; }
      let left = -x.by;
      for (const i of items) if (left && same(i.name, x.name)) { const n = Math.min(left, i.quantity); i.quantity -= n; left -= n; }
      if (left) throw new Error(`${c.name || "The character"} does not have enough ${x.name}.`);
    }
    this.change(id, { items: items.filter((i) => i.quantity > 0 || c.items.some((o) => o.id === i.id && !o.quantity)) });
  }
  copy(id: string) {
    const c = this.list.find((x) => x.id === id);
    if (!c) return;
    const n = { ...($state.snapshot(c) as Character), id: blank(this.system!).id, name: `${c.name || "Unnamed"} (copy)` };
    this.list = [...this.list, n];
    this.openId = n.id;
    this.save();
  }
  remove(id: string) {
    this.list = this.list.filter((c) => c.id !== id);
    if (this.openId === id) { this.openId = ""; this.editing = false; }
    this.save();
  }
  /** Take in a character file. A character already here is not written over. */
  take(text: string): string {
    let v: unknown;
    try { v = JSON.parse(text); } catch { return "That file is not a character."; }
    const found = (Array.isArray(v) ? v : [(v as { character?: unknown })?.character ?? v]).map(normalize).filter((c) => c !== null);
    if (!found.length) return "That file holds no character this program can read.";
    const ids = new Set(this.list.map((c) => c.id));
    const fresh = found.map((c) => (ids.has(c.id) ? { ...c, id: blank(this.system ?? emptySystem).id, name: `${c.name} (from a file)` } : c));
    this.list = [...this.list, ...fresh];
    this.openId = fresh[0].id; this.editing = false;
    this.save();
    return "";
  }
  file(c: Character) { return JSON.stringify({ app: "cindrix-codex", kind: "character", character: $state.snapshot(c) }, null, 2); }

  async options(): Promise<{ page: string; hash: string; options: Options }> {
    const r = await this.host.loadOptions();
    return { page: r.text, hash: r.hash, options: this.system ? structuredClone(optionsOf(this.system)) : { settings: [], backgrounds: [], species: [] } };
  }
  async saveOptions(page: string, hash: string, o: Options) { await this.host.saveOptions(optionsPage(page, o), hash); }
}
const emptySystem = { attributes: [], start: 0 } as unknown as System;
