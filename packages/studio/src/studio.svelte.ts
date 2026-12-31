/** The open project of this window, and the list of known ones. */
import { Library, type VaultClient } from "@cindrix/library-ui";
import { type CampaignSettings, type CampaignSummary, type KnownProject, message, type OpenProject, type ProjectClient, type Templates } from "./client";
import { SoundboardBoard } from "./soundState.svelte";

type Hook = (project: KnownProject | null) => void | Promise<void>;

export class Studio {
  projects = $state.raw<KnownProject[]>([]);
  open = $state.raw<OpenProject | null>(null);
  loaded = $state(false);
  busy = $state(false);
  problem = $state("");
  summary = $state.raw<CampaignSummary | null>(null);
  templates = $state.raw<Templates>({ templates: [], issues: [], user_templates_dir: "" });
  /** The open project's documents: the same index, reader and links as the rules library. */
  readonly documents: Library;
  readonly sounds: SoundboardBoard;
  /** A page something else asked for, such as a search result. The page screen takes it. */
  wanted = $state.raw<{ path: string; anchor: string | null } | null>(null);

  readonly current = $derived(this.projects.find((p) => p.id === this.open?.id) ?? null);
  readonly isCampaign = $derived(this.current?.project_type === "campaign");
  /** What must be saved or refused before the project changes. A hook that throws keeps the project open. */
  private readonly leaving = new Set<() => void | Promise<void>>();
  private readonly changed = new Set<Hook>();
  private starting: Promise<void> | null = null;

  constructor(readonly client: ProjectClient | null, vaults: VaultClient | null) {
    this.documents = new Library(vaults);
    this.sounds = new SoundboardBoard(client);
  }

  start(): Promise<void> { return (this.starting ??= this.load()); }
  private async load() {
    if (!this.client) { this.loaded = true; return; }
    try {
      await this.documents.listen();
      const [projects, current] = await Promise.all([this.client.call<KnownProject[]>("list_projects"), this.client.current()]);
      this.projects = projects;
      this.problem = current.problem ? `The last project was not opened: ${current.problem}` : "";
      if (current.project) await this.show(current.project);
      else await this.tell(null);
      this.templates = await this.client.call<Templates>("get_templates");
    } catch (e) { this.problem = message(e); }
    this.loaded = true;
  }

  /** Run something on the open project. */
  async do<T>(op: string, args: object = {}): Promise<T> {
    if (!this.client || !this.open) throw new Error("Open a campaign or project first.");
    return this.client.in<T>(this.open.id, op, args);
  }
  beforeLeaving(f: () => void | Promise<void>): () => void { this.leaving.add(f); return () => this.leaving.delete(f); }
  onOpened(f: Hook) { this.changed.add(f); }
  private async tell(p: KnownProject | null) { for (const f of this.changed) await f(p); }
  /** Save everything that is waiting. */
  async settle() { for (const f of [...this.leaving]) await f(); }

  /** For the end of the program: pages, then the soundboard. */
  async saveAll() { await this.settle(); await this.sounds.flush(); }

  private async show(o: OpenProject) {
    this.open = o;
    await this.documents.adopt(o.vault);
    await this.sounds.open(o.id);
    await Promise.all([this.refreshSummary(), this.tell(this.current)]);
  }
  async refreshList() { if (this.client) this.projects = await this.client.call<KnownProject[]>("list_projects"); }
  async refreshSummary() {
    this.summary = null;
    if (this.isCampaign) this.summary = await this.do<CampaignSummary>("get_campaign_summary").catch(() => null);
  }

  private async act(f: () => Promise<void>): Promise<boolean> {
    if (this.busy) return false;
    this.busy = true; this.problem = "";
    try { await f(); return true; }
    catch (e) { this.problem = message(e); return false; }
    finally { this.busy = false; }
  }
  select(id: string) {
    return this.act(async () => {
      if (this.open?.id === id) return;
      await this.settle();
      await this.show(await this.client!.open(id));
    });
  }
  /** Add an existing folder that holds a project, and open it. */
  addFolder(path?: string) {
    return this.act(async () => {
      const folder = path ?? (await this.client!.pick("folder"))[0];
      if (!folder) return;
      const p = await this.client!.call<{ id: string }>("open_project_folder", { path: folder });
      await this.enter(p.id);
    });
  }
  /** The example campaign that comes with the program. Opening it again keeps what was changed in it. */
  openExample(folder: string) { return this.act(async () => { await this.enter((await this.client!.call<{ id: string }>("open_example", { folder })).id); }); }
  /** Open a project that was just made. */
  async enter(id: string) {
    await this.settle();
    await this.refreshList();
    await this.show(await this.client!.open(id));
  }
  close() {
    return this.act(async () => {
      await this.settle();
      await this.sounds.close();
      await this.client!.close();
      this.open = null; this.summary = null;
      this.documents.release();
      await this.tell(null);
    });
  }
  /** Take a project off the list. Its folder is not touched. */
  async forget(id: string) {
    if (this.open?.id === id && !(await this.close())) return;
    await this.act(async () => { await this.client!.call("forget_project", { id }); await this.refreshList(); });
  }
  async saveSettings(settings: CampaignSettings) {
    const saved = await this.do<CampaignSettings>("save_campaign_settings", { settings });
    await this.refreshList();
    await this.refreshSummary();
    return saved;
  }
}
