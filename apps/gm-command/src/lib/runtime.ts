/** Tells the desktop shell that the interface is up, and sends interface errors to its log. Does nothing in a browser. */
import { invoke, isTauri } from "@tauri-apps/api/core";

const report = (level: "warn" | "error", message: string) => void invoke("runtime_log", { level, message: message.slice(0, 4000) }).catch(() => {});
const describe = (e: unknown) => (e instanceof Error ? `${e.message}\n${e.stack ?? ""}` : typeof e === "string" ? e : JSON.stringify(e) ?? String(e));

export function startRuntime(): void {
  if (!isTauri()) return;
  // A repeating error must not fill the log.
  let left = 50;
  const once = (message: string) => { if (left-- > 0) report("error", message); };
  addEventListener("error", (e) => once(`error: ${e.message} at ${e.filename}:${e.lineno} ${describe(e.error)}`));
  addEventListener("unhandledrejection", (e) => once(`unhandled: ${describe(e.reason)}`));
  addEventListener("securitypolicyviolation", (e) => once(`blocked by the content policy: ${e.violatedDirective} ${e.blockedURI}`));
}
export function interfaceReady(): void {
  if (isTauri()) void invoke("runtime_ready").catch(() => {});
}
