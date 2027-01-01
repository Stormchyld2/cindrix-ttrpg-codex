/**
 * The open campaign's table records, as files in its own folder (`Records/*.json`).
 *
 * The stores write to the program's storage at once, as before. Every such write is then saved to the folder. When a
 * campaign opens, its files are the truth, unless the program ended with a write still waiting. A file that another
 * program changed is never written over: the version from here is saved beside it.
 */
import { notices } from "@cindrix/services";
import { message, type ProjectClient } from "@cindrix/studio";
import { CAMPAIGN_KEY, campaign, emptyCampaign, type Campaign } from "./campaign.svelte";
import { CHARACTERS_KEY, characters } from "./characters.svelte";
import { type ExportedImage, exportImages, setPictureFiles } from "./handoutImages";
import { mailImageIds } from "./mail.svelte";
import { MAPS_KEY, maps } from "./maps.svelte";
import { NOTES_KEY, notes } from "./notes.svelte";
import { scope, scopedTo } from "./scope.svelte";
import { readJson, writeJson } from "./storage";

/** Optional rules chosen for the campaign, by library. */
export const RULES_KEY = "cindrix.codex:campaign-rules";
/** Characters made by the open library's rules. */
export const PEOPLE_KEY = "cindrix.codex:people";
/** Accounts, debts and markets of a campaign that does not play Blackbox. */
export const ECONOMY_KEY = "cindrix.codex:economy";
export const RECORD_KEYS = { campaign: CAMPAIGN_KEY, maps: MAPS_KEY, notes: NOTES_KEY, characters: CHARACTERS_KEY, people: PEOPLE_KEY, economy: ECONOMY_KEY, rules: RULES_KEY } as const;
type Name = keyof typeof RECORD_KEYS;
const NAMES = Object.keys(RECORD_KEYS) as Name[];
export const WAITING_KEY = "cindrix.codex:records-waiting";
type Waiting = Record<string, Partial<Record<Name, string>>>;
interface FileRecord { text: string; hash: string }
interface Picture { id: string; path: string; name: string; kind: string }
const DELAY_MS = 400;
const has = (o: object, k: string) => Object.hasOwn(o, k);

const storesReload = () => { campaign.reloadFromDisk(); maps.reload(); notes.reload(); characters.reload(); };

export class ProjectRecords {
  /** Why records are not reaching the folder, or empty. */
  problem = $state("");
  private hashes: Partial<Record<Name, string>> = {};
  private pictures = new Map<string, Picture>();
  private timer: ReturnType<typeof setTimeout> | undefined;
  private busy: Promise<void> = Promise.resolve();
  private quiet = false;
  private readable = false;

  /** `reloaded` runs after other records are shown, `taken` after records were copied in. */
  constructor(private readonly client: ProjectClient | null, private readonly reloaded = () => {}, private readonly taken = () => {}) {
    setPictureFiles({
      active: () => !!scope.project && !!this.client,
      save: async (id, img) => { if (this.client) await this.savePicture(scope.project, id, img); },
      load: async (id) => {
        const p = this.pictures.get(id);
        if (!p || !scope.project || !this.client) return null;
        return { name: p.name, blob: new Blob([await this.client.picture(scope.project, p.path)], { type: p.kind }) };
      },
    });
  }
  private show() { storesReload(); this.reloaded(); }
  private async savePicture(project: string, id: string, img: ExportedImage) {
    await this.client!.in(project, "save_picture", { id, name: img.name, kind: img.type, data: img.data });
    if (project === scope.project) this.pictures.set(id, { id, path: `Records/Pictures/${id}.${{ "image/png": "png", "image/jpeg": "jpg", "image/webp": "webp", "image/gif": "gif" }[img.type]}`, name: img.name, kind: img.type });
  }

  private mark(project: string, name: Name, hash: string | null) {
    const all = readJson<Waiting>(WAITING_KEY) ?? {};
    const mine = { ...all[project] };
    if (hash === null) delete mine[name]; else mine[name] ??= hash;
    if (Object.keys(mine).length) all[project] = mine; else delete all[project];
    writeJson(WAITING_KEY, all);
  }
  /** Hears of every write to the program's storage. */
  changed(key: string) {
    const project = scope.project;
    if (!project || this.quiet || !this.client) return;
    const name = NAMES.find((n) => scopedTo(RECORD_KEYS[n], project) === key);
    if (!name) return;
    this.mark(project, name, this.hashes[name] ?? "");
    if (!this.readable) return;
    clearTimeout(this.timer);
    this.timer = setTimeout(() => void this.flush().catch(() => {}), DELAY_MS);
  }
  /** Save what is waiting to the folder. Throws when it cannot be saved; it stays waiting. */
  flush(): Promise<void> {
    clearTimeout(this.timer);
    const project = scope.project;
    const next = this.busy.then(() => this.save(project));
    this.busy = next.catch(() => {});
    return next;
  }
  private async save(project: string) {
    if (!project || !this.client || !this.readable) return;
    for (const name of Object.keys((readJson<Waiting>(WAITING_KEY) ?? {})[project] ?? {}) as Name[]) {
      const key = scopedTo(RECORD_KEYS[name], project);
      const text = localStorage.getItem(key);
      if (text === null) { this.mark(project, name, null); continue; }
      try {
        this.hashes[name] = await this.client.in<string>(project, "save_record", { name, text, hash: this.hashes[name] ?? "" });
        if (localStorage.getItem(key) === text) this.mark(project, name, null);
        this.problem = "";
      } catch (e) {
        this.problem = message(e);
        notices.add({ id: "records", level: "error", text: "The campaign's records could not be saved to its folder. They are kept in the program.", detail: this.problem });
        throw e;
      }
    }
  }

  /** Show the records of this campaign, or with null the ones kept outside any folder. */
  async open(project: { id: string; name: string; project_type: string } | null) {
    this.readable = false;
    this.hashes = {};
    this.pictures.clear();
    this.problem = "";
    if (!project || !this.client || project.project_type !== "campaign") { scope.project = ""; this.show(); return; }
    const { id } = project;
    let files: Record<string, FileRecord> = {};
    try {
      files = await this.client.in<Record<string, FileRecord>>(id, "load_records");
      for (const p of await this.client.in<Picture[]>(id, "list_pictures")) this.pictures.set(p.id, p);
      this.readable = true;
    } catch (e) {
      this.problem = message(e);
      notices.add({ id: "records", level: "error", text: `The table records in "${project.name}" could not be read. Changes are kept in the program and not in the folder.`, detail: this.problem });
    }
    const waiting = (readJson<Waiting>(WAITING_KEY) ?? {})[id] ?? {};
    this.quiet = true;
    try {
      for (const name of NAMES) {
        const key = scopedTo(RECORD_KEYS[name], id), here = localStorage.getItem(key), file = files[name];
        if (file) this.hashes[name] = file.hash;
        if (!file) { if (here !== null && this.readable) this.mark(id, name, ""); continue; }
        if (here === file.text) { this.mark(id, name, null); continue; }
        if (has(waiting, name) && here !== null) {
          if (waiting[name] === file.hash) continue; // Our own unsaved change.
          const at = new Date().toISOString().slice(0, 19).replace(/\D/g, "");
          await this.client.in(id, "save_record", { name: `${name}-from-this-computer-${at}`, text: here, hash: "" });
          notices.add({ id: `records-${name}`, level: "warning", text: `The ${name} record of "${project.name}" was changed both here and in its folder. The folder's version is shown; yours is kept beside it.`, detail: `Records/${name}-from-this-computer-${at}.json` });
          this.mark(id, name, null);
        }
        localStorage.setItem(key, file.text);
      }
      scope.project = id;
      this.show();
      if (!files.campaign && localStorage.getItem(scopedTo(CAMPAIGN_KEY, id)) === null) { this.quiet = false; campaign.replace({ ...emptyCampaign(), name: project.name }); }
    } finally { this.quiet = false; }
    await this.flush().catch(() => {});
  }

  /** Records kept outside any folder that this campaign could take over, or null. */
  readonly loose = $derived.by((): { name: string; what: string } | null => {
    void campaign.savedAt;
    if (!scope.project || this.filled(campaign.value) || maps.list.length || characters.list.length) return null;
    const c = readJson<{ campaign?: Campaign } & Campaign>(CAMPAIGN_KEY);
    const record = (c?.campaign ?? c) as Partial<Campaign> | null;
    const mapCount = (readJson<{ maps?: unknown[] }>(MAPS_KEY)?.maps ?? []).length, sheets = (readJson<unknown[]>(CHARACTERS_KEY) ?? []).length;
    if (!(record && this.filled(record)) && !mapCount && !sheets) return null;
    const n = (v: unknown, one: string, many = `${one}s`) => (Array.isArray(v) && v.length ? `${v.length} ${v.length === 1 ? one : many}` : typeof v === "number" && v ? `${v} ${v === 1 ? one : many}` : "");
    return { name: record?.name || "Unnamed campaign", what: [n(record?.sessions, "session"), n(record?.pcs, "party member"), n(record?.npcs, "NPC"), n(record?.locations, "location"), n(record?.factions, "faction"), n(mapCount, "map"), n(sheets, "character")].filter(Boolean).join(", ") };
  });
  private filled(c: Partial<Campaign>) {
    return (["pcs", "npcs", "locations", "clues", "threads", "handouts", "sessions", "prep", "factions", "encounters"] as const).some((k) => (c[k] as unknown[] | undefined)?.length);
  }
  /** Copy the records kept outside any folder into the open campaign, with their pictures. The originals stay. */
  async takeLoose() {
    const id = scope.project;
    if (!id || !this.client) return;
    const name = campaign.value.name;
    for (const n of NAMES) {
      const text = localStorage.getItem(RECORD_KEYS[n]);
      if (text !== null) localStorage.setItem(scopedTo(RECORD_KEYS[n], id), text);
    }
    this.show();
    if (name && name !== campaign.value.name) campaign.update({ name });
    this.taken();
    for (const n of NAMES) this.changed(scopedTo(RECORD_KEYS[n], id));
    const images = await exportImages([...campaign.handoutImageIds(), ...maps.imageIds(), ...mailImageIds()]);
    for (const [imageId, img] of Object.entries(images)) await this.savePicture(id, imageId, img);
    await this.flush();
  }
}
