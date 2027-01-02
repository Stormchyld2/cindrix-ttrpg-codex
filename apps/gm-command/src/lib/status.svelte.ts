/** What the desktop shell reported at the start: file copies, the last ending, versions. */
import { invoke, isTauri } from "@tauri-apps/api/core";
import type { DurableResult } from "@cindrix/services";

export interface RuntimeInfo { version: string; dataDir: string; logFile: string; lastEnd: string }

class Status {
  desktop = isTauri();
  files = $state.raw<DurableResult | null>(null);
  filesFailed = $state(0);
  info = $state.raw<RuntimeInfo | null>(null);
  readonly lastEnd = $derived(this.info?.lastEnd ?? "");
  readonly filesText = $derived(
    !this.desktop ? "Running in a browser: your work is kept in this browser only."
    : !this.files || this.files.diagnostics.some((d) => d.code === "durable.unavailable") ? "File copies of your work are not available. It is kept in the program's own storage only."
    : this.filesFailed ? "Some changes could not be saved to files. See Diagnostics."
    : "Your work is saved to files as you go, with dated copies.",
  );
  async load() {
    if (this.desktop) this.info = await invoke<RuntimeInfo>("runtime_info").catch(() => null);
  }
}
export const status = new Status();
