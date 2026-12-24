import type { Diagnostic } from "./version";

/** Storage key prefix for the Codex. All new keys use it. */
export const STORAGE_PREFIX = "cindrix.codex";
export const storageKey = (area: string) => `${STORAGE_PREFIX}:${area}`;

/** Legacy Blackbox keys, and the new key each is copied to. Legacy keys are never deleted or edited. */
export const LEGACY_KEY_MAP: Record<string, string> = {
  "blackbox-gm-command:campaign": storageKey("campaign.legacy-blackbox"),
  "blackbox-gm-command:characters": storageKey("characters.legacy-blackbox"),
  "blackbox-gm-command:maps": storageKey("maps.legacy-blackbox"),
  "blackbox-gm-command:session-notes": storageKey("notes.legacy-blackbox"),
  "blackbox-gm-command:notes-font-size": storageKey("notes-font-size.legacy-blackbox"),
  "blackbox-gm-command:settings": storageKey("settings.legacy-blackbox"),
};

export interface KeyValueStore {
  getItem(key: string): string | null;
  setItem(key: string, value: string): void;
}

export interface StorageMigrationReceipt {
  version: 1;
  migratedAt: string;
  copied: string[];
  skipped: { key: string; reason: string }[];
}
export const RECEIPT_KEY = storageKey("migration.receipt");

/**
 * Copy legacy keys to Cindrix keys, once. Each value is checked to be valid JSON first. A key that already exists at the
 * destination is never overwritten, and a failure on one key does not stop or undo the others. The legacy keys stay as
 * they were, which is the backup and the way back.
 */
export function migrateLegacyStorage(store: KeyValueStore, now: string): { receipt: StorageMigrationReceipt; diagnostics: Diagnostic[] } {
  const diagnostics: Diagnostic[] = [];
  const copied: string[] = [];
  const skipped: StorageMigrationReceipt["skipped"] = [];
  for (const [from, to] of Object.entries(LEGACY_KEY_MAP)) {
    const value = store.getItem(from);
    if (value === null) continue;
    if (store.getItem(to) !== null) {
      skipped.push({ key: from, reason: "destination already exists; not overwritten" });
      continue;
    }
    try {
      JSON.parse(value);
    } catch {
      skipped.push({ key: from, reason: "not valid JSON; left untouched" });
      diagnostics.push({ code: "storage.invalid-json", severity: "warning", message: `Legacy value at ${from} is not valid JSON and was not copied.`, where: from });
      continue;
    }
    try {
      store.setItem(to, value);
      if (store.getItem(to) !== value) throw new Error("read-back mismatch");
      copied.push(from);
    } catch (e) {
      skipped.push({ key: from, reason: `write failed: ${(e as Error).message}` });
      diagnostics.push({ code: "storage.write-failed", severity: "error", message: `Could not copy ${from}: ${(e as Error).message}. The original is untouched.`, where: from });
    }
  }
  const receipt: StorageMigrationReceipt = { version: 1, migratedAt: now, copied, skipped };
  try {
    store.setItem(RECEIPT_KEY, JSON.stringify(receipt));
  } catch {
    diagnostics.push({ code: "storage.receipt-failed", severity: "warning", message: "Could not save the migration receipt." });
  }
  return { receipt, diagnostics };
}
