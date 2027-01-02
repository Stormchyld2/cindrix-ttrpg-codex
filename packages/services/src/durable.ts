import type { Diagnostic } from "@cindrix/contracts";

/**
 * Keeps a file copy of everything in the web view's storage.
 *
 * The web view's storage stays the working copy, because the application reads and writes it at once. It can also be
 * cleared, damaged or left behind on another computer. So every change is handed to the desktop shell, which saves it
 * as a file with dated copies, and at the start anything the storage has lost is put back.
 */
export interface DurableRecord { key: string; text: string | null }
export interface DurableBackend {
  load(): Promise<{ records: DurableRecord[]; diagnostics: Diagnostic[] }>;
  put(key: string, text: string | null): Promise<void>;
}
export interface DurableResult { restored: string[]; replacedDamaged: string[]; diagnostics: Diagnostic[] }

const isJson = (t: string) => { try { JSON.parse(t); return true; } catch { return false; } };

/** Call before anything reads the storage. Never throws: without files the application still works, and says so. */
export async function startDurable(storage: Storage, backend: DurableBackend, onError: (key: string, message: string) => void): Promise<DurableResult> {
  const out: DurableResult = { restored: [], replacedDamaged: [], diagnostics: [] };
  const put = (key: string, text: string | null) => void backend.put(key, text).catch((e: unknown) => onError(key, String((e as { message?: unknown })?.message ?? e)));

  let records: DurableRecord[] = [];
  try {
    const all = await backend.load();
    records = all.records;
    out.diagnostics.push(...all.diagnostics);
  } catch (e) {
    out.diagnostics.push({ code: "durable.unavailable", severity: "error", message: `File copies of your data are not available: ${String((e as { message?: unknown })?.message ?? e)}` });
  }
  const saved = new Map(records.map((r) => [r.key, r.text]));
  for (const [key, text] of saved) {
    if (text === null) continue;
    const here = storage.getItem(key);
    if (here === text) continue;
    try {
      if (here === null) {
        storage.setItem(key, text);
        out.restored.push(key);
      } else if (!isJson(here) && isJson(text)) {
        storage.setItem(`${key}:damaged`, here);
        storage.setItem(key, text);
        out.replacedDamaged.push(key);
      }
      // Otherwise the storage is newer: it is always written first.
    } catch (e) {
      out.diagnostics.push({ code: "durable.not-restored", severity: "error", message: `"${key}" is safe in its file but could not be put back: ${String(e)}`, where: key });
      saved.delete(key); // Do not go on to record it as removed.
    }
  }
  for (let i = 0; i < storage.length; i++) {
    const key = storage.key(i)!;
    const text = storage.getItem(key);
    if (text !== null && saved.get(key) !== text) put(key, text);
  }

  // Everything in the application writes through these.
  const proto = Object.getPrototypeOf(storage) as Storage;
  const { setItem, removeItem, clear } = proto;
  proto.setItem = function (this: Storage, key: string, value: string) {
    setItem.call(this, key, value); // Throws when full, as before; then nothing is recorded.
    if (this === storage) put(String(key), String(value));
  };
  proto.removeItem = function (this: Storage, key: string) {
    const had = this === storage && this.getItem(key) !== null;
    removeItem.call(this, key);
    if (had) put(String(key), null);
  };
  proto.clear = function (this: Storage) {
    const keys = this === storage ? Array.from({ length: this.length }, (_, i) => this.key(i)!) : [];
    clear.call(this);
    keys.forEach((k) => put(k, null));
  };
  return out;
}
