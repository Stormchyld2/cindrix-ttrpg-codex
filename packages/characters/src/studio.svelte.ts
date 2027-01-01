/** The characters of the open campaign and the rules they are made by. */
import type { VaultClient } from "@cindrix/library-ui";
import { blank, type Character, documentId, isDocumentId, type Kind, newId, normalize, type Uses, work } from "./character";
import { type DocumentFile, folderOf, fromDocument, markdownOf, readMarkdown, toDocument } from "./document";
import { type Options, optionsOf, optionsPage } from "./options";
import { readSystem, type System, WANTED } from "./system";

/** The campaign folder's character documents. Given by the program, which asks the vault service. */
export interface CharacterFiles {
  load(): Promise<{ files: DocumentFile[]; problems: { path: string; reason: string }[] }>;
  save(input: { path?: string; folder?: string; id?: string; title: string; metadata: Record<string, unknown>; body: string; hash: string }): Promise<{ path: string; id: string; hash: string }>;
  remove(path: string, hash: string): Promise<void>;
  /** What earlier versions kept in the campaign's records file, as written, or null. */
  legacy(): Promise<string | null>;
  /** Set that file aside after its characters were read back from their documents. */
  retire(): Promise<string | null>;
}
/** Where the characters are kept, and the vaults their rules come from. Given by the program. */
export interface Host {
  vaults: VaultClient | null;
  /** The open library, and the open campaign's own folder. */
  library(): { id: string; title: string; version: string } | null;
  campaign(): { id: string; name: string } | null;
  uses(): Uses;
  /** The open campaign's documents. Null when no campaign folder is open: the characters are then kept with the program. */
  files?(): CharacterFiles | null;
  read(): unknown;
  write(list: Character[]): void;
  loadOptions(): Promise<{ text: string; hash: string }>;
  saveOptions(text: string, hash: string): Promise<string>;
}
const reason = (e: unknown) => String((e as { message?: unknown } | null)?.message ?? e);
const WAIT_MS = 400;
/** What a record says apart from when it was written and which file holds it. */
const same = (a: Character, b: Character) => { const f = (c: Character) => JSON.stringify({ ...c, id: "", changed: "" }); return f(a) === f(b); };

export class CharacterStudio {
  list = $state<Character[]>([]);
  openId = $state("");
  /** Being made or changed, rather than read. */
  editing = $state(false);
  system = $state.raw<System | null>(null);
  problem = $state("");
  loading = $state(false);
  /** Files of the characters folder that could not be read, and why. Nothing in them is touched. */
  unreadable = $state.raw<{ path: string; reason: string }[]>([]);
  /** Characters whose file was changed by something else while they had changes here. Nothing is written over it. */
  conflicts = $state<Record<string, string>>({});
  /** What the move from the campaign's old records file did, for the person to read. */
  migration = $state("");
  /** The document of each character as it was last read or written, by character. */
  private files = new Map<string, DocumentFile>();
  /** Old identities of moved characters, so that records which still name them find them. */
  private aliases = new Map<string, string>();
  private dirty = new Set<string>();
  private timers = new Map<string, ReturnType<typeof setTimeout>>();
  private queue: Promise<void> = Promise.resolve();
  private migrated = "";
  private turn = 0;
  private reading = 0;
  readonly current = $derived(this.list.find((c) => c.id === this.openId) ?? null);
  readonly worked = $derived.by(() => (this.system && this.current ? work(this.system, this.current, this.host.uses()) : null));
  /** Whether the open rules can make a character at all. */
  readonly ready = $derived(!!this.system && this.system.attributes.length > 0 && this.system.skills.length > 0 && this.system.shares.length > 0 && this.system.before > 0);
  /** Where the characters are: the campaign's folder, or only this program. */
  get stored(): "folder" | "program" { return this.host.files?.() ? "folder" : "program"; }

  constructor(readonly host: Host) { void this.reload(); }

  /** A character by its identity, or by one it had before it became a document. */
  get(id: string): Character | null { return this.list.find((c) => c.id === id) ?? this.list.find((c) => c.id === this.aliases.get(id)) ?? null; }
  /** The document of a character, for those who want to show where it is. */
  fileOf(id: string): { path: string; hash: string } | null { const f = this.files.get(this.get(id)?.id ?? id); return f ? { path: f.path, hash: f.hash } : null; }
  /** Whether the character is in this campaign's party. A character is a member unless the file says otherwise. */
  member(id: string): boolean { return this.files.get(id)?.metadata.campaign_member !== false; }
  private settle(c: Character) {
    // A character the folder only names has no scores until the rules are known.
    if (this.system && !Object.keys(c.scores).length && !c.record) c.scores = blank(this.system, c.kind).scores;
  }

  /** Read the characters again, after the campaign changed or one of its files did. */
  async reload() {
    const turn = ++this.turn, files = this.host.files?.() ?? null;
    if (!files) {
      const v = this.host.read();
      this.list = Array.isArray(v) ? v.map(normalize).filter((c) => c !== null) : [];
      this.files.clear(); this.aliases.clear(); this.unreadable = [];
      if (!this.current) { this.openId = ""; this.editing = false; }
      return;
    }
    this.reading++;
    try {
      let got = await files.load();
      if (turn !== this.turn) return;
      if (await this.migrate(files, got.files)) { got = await files.load(); if (turn !== this.turn) return; }
      const next: Character[] = [], seen = new Set<string>();
      for (const f of got.files) {
        seen.add(f.id);
        const held = this.list.find((c) => c.id === f.id), was = this.files.get(f.id);
        // What is being changed here is not replaced by the file. Saving will say if the file moved on.
        if (held && this.dirty.has(f.id)) { next.push(held); if (was && was.hash !== f.hash) this.conflicts[f.id] = "This character was changed in its file while it was being changed here."; continue; }
        if (held && was && was.hash === f.hash) { next.push(held); continue; }
        this.files.set(f.id, f);
        const c = fromDocument(f); this.settle(c); next.push(c); this.seen.set(c.id, this.fingerprint(c));
        const old = f.metadata.legacy_ids; if (Array.isArray(old)) for (const o of old) if (typeof o === "string") this.aliases.set(o, f.id);
      }
      // A character that has no file any more (moved or deleted outside) is not kept, unless it has unsaved changes.
      for (const c of this.list) if (!seen.has(c.id) && this.dirty.has(c.id) && !this.files.get(c.id)) next.push(c);
      for (const id of [...this.files.keys()]) if (!seen.has(id)) this.files.delete(id);
      this.list = next;
      this.unreadable = got.problems;
      if (!this.current) { this.openId = ""; this.editing = false; }
      this.problem = "";
    } catch (e) { if (turn === this.turn) this.problem = `The characters of the campaign could not be read: ${reason(e)}`; }
    finally { this.reading--; }
  }

  /**
   * Characters that earlier versions kept in the campaign's records file become documents, once. A character that already
   * has a document (found again by its earlier identity) is not written twice. The old file is set aside, not deleted,
   * and only when every character in it was read back from its document with nothing lost.
   */
  private async migrate(files: CharacterFiles, have: DocumentFile[]): Promise<boolean> {
    const key = this.host.campaign()?.id ?? "";
    if (this.migrated === key) return false;
    const text = await files.legacy();
    if (text === null) { this.migrated = key; return false; }
    let found: Character[] = [];
    try { const v = JSON.parse(text); found = (Array.isArray(v) ? v : []).map(normalize).filter((c) => c !== null); } catch { this.migration = "The campaign's old character file could not be read, so it was left as it is."; this.migrated = key; return false; }
    let wrote = 0;
    for (const old of found) {
      const there = have.find((f) => f.id === old.id || (Array.isArray(f.metadata.legacy_ids) && (f.metadata.legacy_ids as unknown[]).includes(old.id)));
      if (there) continue;
      const c: Character = isDocumentId(old.id) ? old : { ...old, id: documentId() };
      const w = this.system ? work(this.system, c, this.host.uses()) : null, d = toDocument(c, w, null);
      await files.save({ folder: folderOf(c.kind), id: c.id, title: d.title, metadata: { ...d.metadata, legacy_ids: old.id === c.id ? null : [old.id], migrated_from: "Records/people.json", campaign_member: c.kind === "player" ? true : null }, body: d.body, hash: "" });
      wrote++;
    }
    // Read back, and compare with what was there.
    const now = await files.load();
    const lost = found.filter((old) => { const f = now.files.find((x) => x.id === old.id || (Array.isArray(x.metadata.legacy_ids) && (x.metadata.legacy_ids as unknown[]).includes(old.id))); return !f || !same(fromDocument(f), { ...old, id: "" }); });
    if (lost.length) { this.migration = `${found.length - lost.length} of ${found.length} characters were moved into documents and read back. ${lost.map((c) => c.name || "Unnamed").join(", ")} could not be checked, so the old file stays where it is.`; this.migrated = key; return wrote > 0; }
    const moved = await files.retire();
    this.migration = found.length ? `${wrote} of ${found.length} characters moved into documents of the Characters folder; ${found.length - wrote} already had one. The old file is kept as ${moved ?? "a renamed copy"}.` : "";
    this.migrated = key;
    return wrote > 0 || !!moved;
  }

  /** Read the rules again. Called when the library, the campaign or a file of either changes. */
  async refresh() {
    const { vaults } = this.host, library = this.host.library(), campaign = this.host.campaign(), mine = ++this.rulesTurn;
    if (!vaults || !library) { this.system = null; return; }
    this.loading = !this.system;
    try {
      const [a, b] = await Promise.all([vaults.tables(library.id, WANTED), campaign ? vaults.tables(campaign.id, WANTED) : []]);
      if (mine !== this.rulesTurn) return;
      let system = readSystem(a, b);
      if (system.attributes.length) {
        // Ready creatures have a column for each attribute, so their table can only be asked for now.
        const wanted = [["Template", ...system.attributes.map((x) => x.id)]];
        const more = await Promise.all([vaults.tables(library.id, wanted), campaign ? vaults.tables(campaign.id, wanted) : []]);
        if (mine !== this.rulesTurn) return;
        if (more.some((x) => x.length)) system = readSystem([...a, ...more[0]], [...b, ...more[1]]);
      }
      this.system = system;
      for (const c of this.list) this.settle(c);
      this.problem = "";
    } catch (e) { if (mine === this.rulesTurn) { this.problem = reason(e); this.system = null; } }
    finally { if (mine === this.rulesTurn) this.loading = false; }
    // Characters moved from the old file before the rules were known are written again with their sheets.
    if (this.system) for (const c of this.list) if (this.files.get(c.id) && /worked out when the rules are open/.test(this.files.get(c.id)!.body)) this.touch(c.id);
  }
  private rulesTurn = 0;

  // Saving. One character at a time, each after a short pause, so that typing is not a file write for every letter.
  private touch(id: string) {
    this.dirty.add(id);
    if (!this.host.files?.()) { this.writeDevice(); return; }
    clearTimeout(this.timers.get(id));
    this.timers.set(id, setTimeout(() => void this.saveOne(id).catch(() => {}), WAIT_MS));
  }
  private writeDevice() { this.host.write($state.snapshot(this.list) as Character[]); this.dirty.clear(); }
  /** Write every change that is waiting. Throws when one cannot be written; it stays waiting. */
  async flush() {
    for (const id of [...this.timers.keys()]) { clearTimeout(this.timers.get(id)); this.timers.delete(id); }
    for (const id of [...this.dirty]) await this.saveOne(id);
    await this.queue;
  }
  private saveOne(id: string): Promise<void> {
    const next = this.queue.then(() => this.write(id));
    this.queue = next.catch(() => {});
    return next;
  }
  private async write(id: string) {
    this.timers.delete(id);
    const files = this.host.files?.(), c = this.list.find((x) => x.id === id);
    if (!files || !c || !this.dirty.has(id)) return;
    const prior = this.files.get(id) ?? null, snap = $state.snapshot(c) as Character;
    const d = toDocument(snap, this.system ? work(this.system, snap, this.host.uses()) : null, prior);
    // Nothing to write: a field was left, or an edit put the same text back. The file is not touched, so a change made
    // to it elsewhere cannot be mistaken for ours.
    // The time of the change is part of the record, so a change that is only that is not one.
    const same = prior ? toDocument({ ...snap, changed: fromDocument(prior).changed }, this.system ? work(this.system, snap, this.host.uses()) : null, prior) : null;
    if (prior && same && same.body === prior.body && same.title === prior.title && Object.entries(same.metadata).every(([k, v]) => JSON.stringify(prior.metadata[k] ?? null) === JSON.stringify(v ?? null))) { this.dirty.delete(id); return; }
    try {
      const saved = await files.save({ path: prior?.path, folder: folderOf(snap.kind), id: prior ? undefined : snap.id, title: d.title, metadata: { ...d.metadata, ...(prior ? {} : snap.kind === "player" ? { campaign_member: true } : {}) }, body: d.body, hash: prior?.hash ?? "" });
      this.files.set(id, { path: saved.path, id: saved.id, title: d.title, metadata: { ...(prior?.metadata ?? {}), ...d.metadata }, body: d.body, hash: saved.hash });
      // Changed again while it was being written: it stays waiting.
      if (JSON.stringify($state.snapshot(this.list.find((x) => x.id === id))) === JSON.stringify(snap)) this.dirty.delete(id);
      this.seen.set(id, this.fingerprint(snap));
      delete this.conflicts[id];
      this.problem = "";
    } catch (e) {
      const why = reason(e);
      if (/conflict/i.test(why)) this.conflicts[id] = why; else this.problem = `${snap.name || "A character"} could not be saved: ${why}`;
      throw e;
    }
  }
  /** A character that changed in its file while it changed here: keep the file's version, or this one. */
  async resolve(id: string, keep: "file" | "mine") {
    const files = this.host.files?.(); if (!files) return;
    const got = await files.load(), f = got.files.find((x) => x.id === id);
    if (!f) { delete this.conflicts[id]; this.dirty.delete(id); await this.reload(); return; }
    if (keep === "file") {
      this.files.set(id, f); const c = fromDocument(f); this.settle(c);
      this.list = this.list.map((x) => (x.id === id ? c : x)); this.dirty.delete(id); delete this.conflicts[id];
    } else {
      this.files.set(id, { ...f }); delete this.conflicts[id]; this.touch(id);
    }
  }

  change(id: string, patch: Partial<Character>) {
    const c = this.get(id);
    if (!c) return;
    Object.assign(c, patch, { changed: new Date().toISOString() });
    this.touch(c.id);
  }
  /** Save after the open character was changed in place. */
  touched() {
    const c = this.current;
    if (!c) return;
    // Leaving a field that was not changed is not a change: the file is not written, so what was done to it elsewhere is not in the way.
    if (this.files.has(c.id) && this.fingerprint(c) === this.seen.get(c.id)) return;
    this.change(c.id, {});
  }
  private seen = new Map<string, string>();
  private fingerprint(c: Character): string { return JSON.stringify({ ...($state.snapshot(c) as Character), changed: "" }); }
  /** Whether the character is in the party, and the way to put it in or take it out without deleting anything. */
  async setMember(id: string, member: boolean) {
    const files = this.host.files?.(), f = this.files.get(id);
    if (!files || !f) return;
    await this.flush().catch(() => {});
    const now = this.files.get(id)!, r = await files.save({ path: now.path, title: now.title, metadata: { campaign_member: member }, body: now.body, hash: now.hash });
    this.files.set(id, { ...now, metadata: { ...now.metadata, campaign_member: member }, hash: r.hash });
  }
  create(kind: Kind, over: Partial<Character> = {}) {
    if (!this.system) return;
    const l = this.host.library();
    const c: Character = { ...blank(this.system, kind), rules: l ? [l.title, l.version].filter(Boolean).join(", ") : "", funds: this.system.options["starting funds"] ?? "", ...over };
    this.list = [...this.list, c];
    this.openId = c.id; this.editing = true;
    this.touch(c.id);
  }
  /** Put goods on a character's list, or take them off. Nothing is taken that is not there. */
  carry(id: string, changes: { name: string; by: number; kg: number }[]) {
    const c = this.get(id);
    if (!c) throw new Error("The character is no longer here.");
    const items = ($state.snapshot(c.items) as Character["items"]).map((i) => ({ ...i })), same = (a: string, b: string) => a.trim().toLowerCase() === b.trim().toLowerCase();
    for (const x of changes) {
      if (x.by > 0) { const was = items.find((i) => same(i.name, x.name) && !i.owner); if (was) was.quantity += x.by; else items.push({ id: newId(), name: x.name, quantity: x.by, kg: x.kg, owner: "", note: "" }); continue; }
      let left = -x.by;
      for (const i of items) if (left && same(i.name, x.name)) { const n = Math.min(left, i.quantity); i.quantity -= n; left -= n; }
      if (left) throw new Error(`${c.name || "The character"} does not have enough ${x.name}.`);
    }
    this.change(c.id, { items: items.filter((i) => i.quantity > 0 || c.items.some((o) => o.id === i.id && !o.quantity)) });
  }
  copy(id: string) {
    const c = this.list.find((x) => x.id === id);
    if (!c) return;
    const n = { ...($state.snapshot(c) as Character), id: documentId(), name: `${c.name || "Unnamed"} (copy)` };
    this.list = [...this.list, n];
    this.openId = n.id;
    this.touch(n.id);
  }
  /** Delete a character. The document goes to the campaign's trash, where it can be restored. */
  async remove(id: string) {
    const files = this.host.files?.(), f = this.files.get(id);
    clearTimeout(this.timers.get(id)); this.timers.delete(id); this.dirty.delete(id);
    this.list = this.list.filter((c) => c.id !== id);
    if (this.openId === id) { this.openId = ""; this.editing = false; }
    if (!files) { this.writeDevice(); return; }
    if (f) { try { await this.queue; await files.remove(f.path, this.files.get(id)?.hash ?? f.hash); this.files.delete(id); } catch (e) { this.problem = `${f.title || "The character"} could not be deleted: ${reason(e)}`; await this.reload(); } }
  }
  /** Take in a character file: the program's own JSON, or an ordinary Markdown character document. A character already here is not written over. */
  take(text: string, name = ""): string {
    const asMarkdown = /\.(md|markdown|txt)$/i.test(name) || (!/^\s*[[{]/.test(text) && /^---\n|^#\s/m.test(text));
    let found: Character[];
    if (asMarkdown) {
      const c = fromDocument(readMarkdown(name || "Character.md", text, documentId()));
      if (!c.name.trim()) return "That file holds no character this program can read.";
      this.settleImported(c); found = [c];
    } else {
      let v: unknown;
      try { v = JSON.parse(text); } catch { return "That file is not a character."; }
      found = (Array.isArray(v) ? v : [(v as { character?: unknown })?.character ?? v]).map(normalize).filter((c) => c !== null);
      if (!found.length) return "That file holds no character this program can read.";
    }
    const ids = new Set(this.list.map((c) => c.id));
    const fresh = found.map((c) => (ids.has(c.id) || !isDocumentId(c.id) ? { ...c, id: documentId(), name: ids.has(c.id) ? `${c.name} (from a file)` : c.name } : c));
    this.list = [...this.list, ...fresh];
    this.openId = fresh[0].id; this.editing = false;
    for (const c of fresh) this.touch(c.id);
    return "";
  }
  private settleImported(c: Character) { this.settle(c); }
  /** The document as a file: what is saved in the campaign folder, for another editor or for paper. */
  markdown(c: Character): string {
    const d = toDocument($state.snapshot(c) as Character, this.system ? work(this.system, c, this.host.uses()) : null, this.files.get(c.id) ?? null);
    return markdownOf({ title: d.title, id: c.id, metadata: { ...this.files.get(c.id)?.metadata, ...d.metadata }, body: d.body });
  }
  /** The program's own JSON, for moving a character between programs. It is not where characters are kept. */
  file(c: Character) { return JSON.stringify({ app: "cindrix-codex", kind: "character", character: $state.snapshot(c) }, null, 2); }

  async options(): Promise<{ page: string; hash: string; options: Options }> {
    const r = await this.host.loadOptions();
    return { page: r.text, hash: r.hash, options: this.system ? structuredClone(optionsOf(this.system)) : { settings: [], backgrounds: [], species: [] } };
  }
  async saveOptions(page: string, hash: string, o: Options) { await this.host.saveOptions(optionsPage(page, o), hash); }
}
