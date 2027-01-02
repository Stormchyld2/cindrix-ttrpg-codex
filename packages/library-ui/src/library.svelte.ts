/** State of the Library view. One vault is shown at a time; the service may hold more. */
import { asError, type Changes, type Diagnostic, type DocumentItem, type DocumentView, type FileResults, type KnownVault, type Place, type Results, type Standing, type Summary, type VaultClient, type VaultError } from "./client";
import { foldersOf, isCurrent, NOT_CURRENT } from "./tree";

const PAGE = 50;

export class Library {
  phase = $state<"starting" | "none" | "opening" | "open">("starting");
  vault = $state.raw<Summary | null>(null);
  recent = $state.raw<KnownVault[]>([]);
  problem = $state.raw<VaultError | null>(null);
  notes = $state.raw<Diagnostic[]>([]);
  documents = $state.raw<DocumentItem[]>([]);
  diagnostics = $state.raw<Diagnostic[]>([]);
  document = $state.raw<DocumentView | null>(null);
  /** Heading to show. A new object each time, so the same heading can be asked for twice. */
  target = $state.raw<{ anchor: string | null }>({ anchor: null });
  /** A short message about the last action, such as a link that leads nowhere. */
  message = $state("");
  choices = $state.raw<string[]>([]);
  /** An address waiting for the user's yes. */
  address = $state("");

  text = $state("");
  results = $state.raw<Results | null>(null);
  /** What the files that are not documents hold, or null while nothing is searched. */
  files = $state.raw<FileResults | null>(null);
  searching = $state(false);
  /** Also show and search material that is not current. */
  everything = $state(false);
  limit = $state(PAGE);
  expanded = $state<Record<string, boolean>>({});

  private back = $state.raw<Place[]>([]);
  private forward = $state.raw<Place[]>([]);
  readonly canGoBack = $derived(this.back.length > 0);
  readonly canGoForward = $derived(this.forward.length > 0);
  readonly shown = $derived(this.everything ? this.documents : this.documents.filter((d) => isCurrent(d.class)));

  private starting: Promise<void> | null = null;
  // Only the newest request of each kind may show its answer.
  private openTurn = 0;
  private searchTurn = 0;
  private vaultTurn = 0;

  /** `modules` gives the optional modules in use, or null to search them all. */
  constructor(readonly client: VaultClient | null, private readonly modules: () => string[] | null = () => null) {}

  /** Search without changing what the Library shows. */
  async find(text: string, limit: number): Promise<Results | null> {
    const modules = this.modules();
    return this.vault && text.trim() ? this.client!.search(this.vault.id, { text, limit, ...(modules ? { modules } : {}) }) : null;
  }

  /** Bring back the last vault and document. Safe to call each time the view appears. */
  start(): Promise<void> {
    return (this.starting ??= this.restore());
  }
  /** Hear about changes on disk. */
  async listen() { await this.client?.onChange((c) => void this.changed(c)); }
  /** Show a vault that something else opened, such as the open project. */
  adopt(vault: Summary, place?: Place) { return this.show(vault, place); }
  /** Stop showing it without closing it. */
  release() {
    this.vaultTurn++; this.openTurn++; this.searchTurn++;
    this.vault = null; this.documents = []; this.document = null; this.diagnostics = []; this.results = null; this.text = "";
    this.phase = "none";
  }
  private async restore() {
    if (!this.client) { this.phase = "none"; return; }
    try {
      await this.listen();
      const r = await this.client.restore();
      this.recent = r.workspace.vaults;
      this.notes = r.notes;
      this.problem = r.problem;
      if (r.vault) await this.show(r.vault, r.workspace.places[r.vault.id]);
      else this.phase = "none";
    } catch (e) {
      this.problem = asError(e);
      this.phase = "none";
    }
  }

  private async show(vault: Summary, place?: Place) {
    const client = this.client!;
    const turn = ++this.vaultTurn;
    this.openTurn++; this.searchTurn++;
    this.document = null; this.back = []; this.forward = []; this.expanded = {};
    this.text = ""; this.results = null; this.files = null; this.searching = false; this.message = ""; this.choices = []; this.address = "";
    const documents = await client.documents(vault.id);
    if (turn !== this.vaultTurn) return;
    this.vault = vault;
    this.documents = documents;
    this.recent = [{ id: vault.id, path: vault.path, title: vault.title, access: vault.access }, ...this.recent.filter((v) => v.id !== vault.id)];
    this.problem = null;
    this.phase = "open";
    void this.loadDiagnostics();
    if (place && documents.some((d) => d.path === place.document)) await this.go(place.document, place.anchor ?? null, "replace");
    else {
      const readme = documents.find((d) => d.path.toLowerCase() === "readme.md");
      if (readme) await this.go(readme.path, null, "replace");
    }
  }
  private async loadDiagnostics() {
    const id = this.vault?.id;
    if (!id) return;
    const d = await this.client!.diagnostics(id).catch(() => []);
    if (this.vault?.id === id) this.diagnostics = d;
  }

  private async opening(f: () => Promise<Summary | null>) {
    const before = this.phase;
    this.phase = "opening";
    this.problem = null;
    try {
      const v = await f();
      if (v) await this.show(v);
      else this.phase = before;
    } catch (e) {
      this.problem = asError(e);
      this.phase = this.vault ? "open" : "none";
    }
  }
  choose() { return this.opening(() => this.client!.choose()); }
  open(path: string) { return this.opening(() => this.client!.open(path)); }
  async close() {
    const id = this.vault?.id;
    this.release();
    if (id) await this.client!.close(id).catch((e) => { this.problem = asError(e); });
  }
  async forget(id: string) {
    if (this.vault?.id === id) await this.close();
    try {
      await this.client!.forget(id);
      this.recent = this.recent.filter((v) => v.id !== id);
    } catch (e) { this.problem = asError(e); }
  }

  /** Open a document by path or id, at a heading if one is given. */
  async go(key: string, anchor: string | null = null, history: "push" | "replace" | "keep" = "push") {
    const vault = this.vault;
    if (!vault) return;
    const turn = ++this.openTurn;
    this.message = ""; this.choices = []; this.address = "";
    try {
      const same = this.document && (this.document.path === key || this.document.id === key);
      const d = same && history !== "keep" ? this.document! : await this.client!.document(vault.id, key);
      if (turn !== this.openTurn) return;
      if (history === "push" && this.document) {
        this.back = [...this.back, { document: this.document.path, anchor: this.target.anchor }].slice(-100);
        this.forward = [];
      }
      this.document = d;
      this.target = { anchor };
      for (const f of foldersOf(d.path)) this.expanded[f] = true;
      this.client!.remember(vault.id, { document: d.path, anchor }).catch((e) => { this.message = asError(e).message; });
    } catch (e) {
      if (turn === this.openTurn) this.message = `${key}: ${asError(e).message}`;
    }
  }
  private async step(from: "back" | "forward") {
    const list = this[from];
    const place = list.at(-1);
    if (!place || !this.document) return;
    const here = { document: this.document.path, anchor: this.target.anchor };
    this[from] = list.slice(0, -1);
    const other = from === "back" ? "forward" : "back";
    this[other] = [...this[other], here];
    await this.go(place.document, place.anchor ?? null, "replace");
  }
  goBack() { return this.step("back"); }
  goForward() { return this.step("forward"); }

  async search(text = this.text, limit = PAGE) {
    this.text = text;
    this.limit = limit;
    const turn = ++this.searchTurn;
    if (!this.vault || !text.trim()) { this.results = null; this.files = null; this.searching = false; return; }
    this.searching = true;
    try {
      const modules = this.modules();
      const all: Standing[] = ["rules", "game", "reference", "unclassified", ...NOT_CURRENT];
      const r = await this.client!.search(this.vault.id, { text, limit, ...(this.everything ? { standings: all } : modules ? { modules } : {}) });
      if (turn !== this.searchTurn) return;
      this.results = r;
      // The pages come first. The first look into a folder of PDF files takes a moment.
      const files = await this.client!.searchFiles(this.vault.id, text, 20, this.everything);
      if (turn === this.searchTurn) this.files = files;
    } catch (e) {
      if (turn === this.searchTurn) this.message = asError(e).message;
    } finally {
      if (turn === this.searchTurn) this.searching = false;
    }
  }
  more() { return this.search(this.text, this.limit + PAGE); }
  setEverything(on: boolean) {
    this.everything = on;
    return this.search(this.text);
  }

  async refresh(rebuild = false) {
    if (!this.vault) return;
    const vault = this.vault;
    this.message = "";
    try {
      const c = await this.client!.refresh(vault.id, rebuild);
      await this.changed(c, true);
      const n = c.added.length + c.changed.length + c.removed.length + c.moved.length;
      if (this.vault?.available) this.message = n ? `${n} file${n === 1 ? "" : "s"} changed.` : "Everything is up to date.";
    } catch (e) { this.message = asError(e).message; }
  }

  /** The folder changed on disk. */
  private async changed(c: Changes, always = false) {
    const vault = this.vault;
    if (!vault || c.vault !== vault.id) return;
    try {
      const [summary, documents] = await Promise.all([this.client!.summary(vault.id), this.client!.documents(vault.id)]);
      if (this.vault?.id !== vault.id) return;
      this.vault = summary;
      this.documents = documents;
      void this.loadDiagnostics();
      if (!summary.available) return; // Keep showing what was open.
      const open = this.document;
      if (open) {
        const moved = c.moved.find(([from]) => from === open.path)?.[1];
        if (c.removed.includes(open.path)) this.message = "This document was deleted or renamed. You are reading the last copy that was opened.";
        else if (moved || always || c.changed.includes(open.path) || c.available) await this.go(moved ?? open.path, this.target.anchor, "keep");
      }
      if (this.text.trim()) await this.search(this.text, this.limit);
    } catch (e) { this.message = asError(e).message; }
  }

  /** Follow a link element made by the vault service. */
  async follow(data: DOMStringMap) {
    this.message = ""; this.choices = []; this.address = "";
    if (data.doc) return this.go(data.doc, data.anchor ?? null);
    if (data.choices) { this.choices = data.choices.split("\n"); return; }
    if (data.external) { this.address = data.external; return; }
    if (data.attachment) return this.openFile(data.attachment);
    if (data.folder !== undefined) {
      this.text = ""; this.results = null; this.files = null;
      for (const f of [...foldersOf(data.folder), data.folder]) this.expanded[f] = true;
      if (!this.shown.some((d) => d.path.startsWith(`${data.folder}/`))) this.message = `The folder "${data.folder}" holds no current documents.`;
    }
  }
  async openFile(path: string) {
    if (!this.vault) return;
    try {
      const how = await this.client!.openFile(this.vault.id, path);
      this.message = how === "opened" ? "Opened in another program." : "Shown in its folder. The Codex does not start this kind of file.";
    } catch (e) { this.message = asError(e).message; }
  }
  async openAddress() {
    const a = this.address;
    this.address = "";
    try { await this.client!.openAddress(a); } catch (e) { this.message = asError(e).message; }
  }
}
