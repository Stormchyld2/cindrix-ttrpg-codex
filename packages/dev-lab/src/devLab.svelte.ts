/** State of the Dev Lab. One for the window, so a session goes on while other screens are shown. */
import { type LabClient, type LabSettings, type Mechanics, message, type Overview, type Session } from "./client";

const OFF: LabSettings = { enabled: false, ai: { enabled: false, url: "", model: "", allow_remote: false } };

export class DevLab {
  settings = $state.raw<LabSettings>(OFF);
  overview = $state.raw<Overview | null>(null);
  mechanics = $state.raw<Mechanics | null>(null);
  session = $state.raw<Session | null>(null);
  busy = $state(false);
  error = $state("");
  /** The folder that is open, as it was asked for. "sample" is the game that ships for trying things out. */
  source = $state("");
  private ready: Promise<void> | null = null;

  readonly client: LabClient | null;
  constructor(client: LabClient | null) { this.client = client; }
  get on() { return !!this.client && this.settings.enabled; }

  /** Reads the settings only. No rules are opened until a screen needs them. */
  start(): Promise<void> {
    return (this.ready ??= (async () => {
      if (!this.client) return;
      try {
        await this.client.onSession((s) => { if (!this.session || s.run === this.session.run) this.session = s; });
        this.settings = await this.client.call<LabSettings>("settings");
      } catch (e) { this.error = message(e); }
    })());
  }
  do<T>(op: string, args: object = {}): Promise<T> {
    if (!this.client) return Promise.reject(new Error("The Dev Lab works in the desktop application."));
    return this.client.call<T>(op, args);
  }
  async save(settings: LabSettings) {
    this.settings = await this.do<LabSettings>("save_settings", { settings });
    if (!settings.enabled) { this.overview = null; this.mechanics = null; this.session = null; this.source = ""; }
    else if (!settings.ai.enabled && this.session?.ai) this.session = null;
  }
  /** Opens a rules folder, or reads it again. */
  async open(path: string, modules: string[] = []) {
    if (this.busy) return;
    this.busy = true; this.error = "";
    try {
      this.overview = path === "sample" ? await this.do<Overview>("open_sample") : await this.do<Overview>("open", { path, modules });
      this.source = path;
      this.mechanics = await this.do<Mechanics>("mechanics");
      this.session = null;
      await this.do("stop");
    } catch (e) { this.error = message(e); }
    this.busy = false;
  }
  async play(op: "start" | "resume" | "act" | "auto" | "pause", args: object = {}) {
    // The answer can come after the first news of the turn it starts, which must not be put back.
    if (op === "start" || op === "resume") { this.session = null; this.session = await this.do<Session>(op, args); return; }
    const s = await this.do<Session>(op, args);
    if (this.session && s.lines.length >= this.session.lines.length && (s.busy || !this.session.busy)) this.session = { ...s, busy: s.busy };
  }
}
