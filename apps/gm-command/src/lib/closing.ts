/** Saves what is still waiting before the window closes. A page that cannot be saved keeps the window open once. */
import { notices } from "@cindrix/services";
import { isTauri } from "@tauri-apps/api/core";
import { getCurrentWindow } from "@tauri-apps/api/window";

const LIMIT_MS = 5000;

/** Runs `settle`, but never waits longer than the limit. Returns the reason when it failed. */
export async function trySettle(settle: () => Promise<void>, limit = LIMIT_MS): Promise<string | null> {
  let timer: ReturnType<typeof setTimeout> | undefined;
  const late = new Promise<never>((_, no) => { timer = setTimeout(() => no(new Error("Saving is taking too long.")), limit); });
  try { await Promise.race([settle(), late]); return null; }
  catch (e) { return e instanceof Error ? e.message : String((e as { message?: unknown } | null)?.message ?? e); }
  finally { clearTimeout(timer); }
}

export async function saveBeforeClosing(settle: () => Promise<void>) {
  if (!isTauri()) return;
  let warned = false;
  await getCurrentWindow().onCloseRequested(async (e) => {
    const why = await trySettle(settle);
    if (!why || warned) return;
    warned = true;
    e.preventDefault();
    notices.add({ id: "closing", level: "error", text: "The open page could not be saved. Close Codex again to leave without it.", detail: why });
  });
}
