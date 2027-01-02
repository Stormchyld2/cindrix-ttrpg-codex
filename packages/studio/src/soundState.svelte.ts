/**
 * The one soundboard of the application. It lives outside every screen, so a sound keeps playing while the user moves
 * between workspaces. With a project open, its board is `Assets/Audio/soundboard.json` in that project. Without one,
 * the built-in sounds work and the board is kept with the application's settings.
 */
import { message, type ProjectClient } from "./client";
import { type AudioFile, createPad, defaultLayout, SoundboardEngine, type SoundboardLayout } from "./soundEngine.svelte";

const SAVE_DELAY_MS = 400;
export const LOOSE_KEY = "cindrix.codex:soundboard";
const loose = (): SoundboardLayout | null => {
  try {
    const l = JSON.parse(globalThis.localStorage?.getItem(LOOSE_KEY) ?? "null") as SoundboardLayout | null;
    return l && Array.isArray(l.pads) && l.channels?.music && l.channels.ambient && l.channels.effects ? l : null;
  } catch { return null; }
};

export class SoundboardBoard {
  layout = $state.raw<SoundboardLayout>(loose() ?? defaultLayout());
  files = $state.raw<AudioFile[]>([]);
  loading = $state(false);
  error = $state("");
  saveState = $state<"idle" | "saving" | "saved" | "error">("idle");
  project = $state("");
  readonly engine: SoundboardEngine;
  private timer: ReturnType<typeof setTimeout> | null = null;

  constructor(private readonly client: ProjectClient | null) {
    this.engine = new SoundboardEngine(this.layout, (file) => {
      if (!this.client || !this.project) return Promise.reject(new Error("Open the project this sound belongs to."));
      return this.client.audio(this.project, file);
    });
  }

  private use(layout: SoundboardLayout, files: AudioFile[]) {
    this.engine.stopAll();
    for (const pad of this.layout.pads) this.engine.forget(pad.file);
    this.layout = layout;
    this.files = files;
    this.engine.setLayout(layout);
    this.saveState = "idle";
  }
  /** Show a project's board. Opening the same one again keeps the sound going. */
  async open(project: string) {
    if (project === this.project || !this.client) return;
    await this.flush();
    this.project = project;
    this.loading = true;
    this.error = "";
    this.use({ ...defaultLayout(), pads: [] }, []);
    try {
      const [layout, files] = await Promise.all([this.client.in<SoundboardLayout | null>(project, "load_soundboard"), this.client.in<AudioFile[]>(project, "list_audio")]);
      if (project === this.project) this.use(layout ?? defaultLayout(), files);
    } catch (e) { if (project === this.project) this.error = message(e); }
    finally { if (project === this.project) this.loading = false; }
  }
  async close() {
    await this.flush();
    this.project = "";
    this.error = "";
    this.use(loose() ?? defaultLayout(), []);
  }
  async refreshFiles() {
    if (!this.client || !this.project) return;
    try {
      this.files = await this.client.in<AudioFile[]>(this.project, "list_audio");
      for (const pad of this.layout.pads) this.engine.forget(pad.file);
    } catch (e) { this.error = message(e); }
  }
  /** Copy sounds chosen by the user into the project and put them on the board. */
  async importFiles() {
    if (!this.client || !this.project) return;
    this.error = "";
    try {
      const files = await this.client.pick("audio");
      if (!files.length) return;
      const added = await this.client.in<string[]>(this.project, "import_audio", { files });
      await this.refreshFiles();
      this.commit({ ...this.layout, pads: [...this.layout.pads, ...added.map((f) => createPad(f))] });
    } catch (e) { this.error = `The sounds were not added: ${message(e)}`; }
  }

  /** Apply a change now and save it shortly after. */
  commit(next: SoundboardLayout) {
    this.layout = next;
    this.engine.setLayout(next);
    this.saveState = "saving";
    if (this.timer) clearTimeout(this.timer);
    this.timer = setTimeout(() => void this.save(), SAVE_DELAY_MS);
  }
  async flush() {
    if (!this.timer) return;
    clearTimeout(this.timer);
    await this.save();
  }
  private async save() {
    this.timer = null;
    const { project, layout } = this;
    try {
      if (project) await this.client!.in(project, "save_soundboard", { layout });
      else globalThis.localStorage?.setItem(LOOSE_KEY, JSON.stringify(layout));
      if (project === this.project && !this.timer) this.saveState = "saved";
    } catch (e) {
      this.saveState = "error";
      this.error = `The soundboard could not be saved: ${message(e)}`;
    }
  }
}
