import "@blackbox/shared-ui/tokens.css";
import "@blackbox/shared-ui/base.css";
import "./app.css";
import { invoke, isTauri } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { notices, startDurable } from "@cindrix/services";
import { mount } from "svelte";
import { saveBeforeClosing } from "./lib/closing";
import { interfaceReady, startRuntime } from "./lib/runtime";
import { status } from "./lib/status.svelte";

const CAST = new URLSearchParams(location.search).get("cast") === "1";

/** "campaign", not the storage key, which keeps an older product name so that saved work stays readable. */
const plain = (key: string) => key.replace(/^[^:]*:/, "").replaceAll("-", " ");

/** Files first: the rest of the application reads its storage as soon as it loads. */
let written: ((key: string) => void) | null = null;
async function restoreWork() {
  const failed = (key: string, message: string) => {
    status.filesFailed++;
    notices.add({ id: `file:${key}`, level: "error", text: "A change could not be saved to its file. It is kept in the program's own storage.", detail: `${plain(key)}: ${message}` });
  };
  void listen<[string, string]>("record-failed", (e) => failed(...e.payload));
  const r = await startDurable(localStorage, { load: () => invoke("records_load"), put: (key, text) => { written?.(key); return invoke("record_put", { key, text }); } }, failed);
  status.files = r;
  if (r.restored.length || r.replacedDamaged.length) notices.add({ id: "restored", level: "warning", text: `Work was missing or damaged in the program's storage and was brought back from its files (${r.restored.length + r.replacedDamaged.length}).`, detail: [...r.restored, ...r.replacedDamaged].map(plain).join(", ") });
  for (const d of r.diagnostics) if (d.severity !== "info") notices.add({ level: d.severity, text: d.message });
  await status.load();
  if (status.lastEnd === "unexpected") notices.add({ id: "last-end", level: "warning", text: "Codex did not close normally last time. Your saved work was checked." });
}

async function start() {
  // The player-facing cast window has no access to application commands.
  const main = !CAST;
  if (main) startRuntime();
  if (main && isTauri()) await restoreWork();
  const [{ default: App }, { devLab, library, records, studio }] = await Promise.all([import("./App.svelte"), import("./lib/context")]);
  written = (key) => records.changed(key);
  if (main) await saveBeforeClosing(() => studio.saveAll());
  mount(App, { target: document.getElementById("app")! });
  if (main) {
    interfaceReady();
    // The last vault is ready before the Library is opened.
    void library.start();
    void studio.start();
    // Reads whether it is switched on. It opens nothing until it is used.
    void devLab.start();
  }
}
void start();
