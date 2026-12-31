import { CONTRACT_VERSION, type Diagnostic } from "./version";

export const CAMPAIGN_FORMAT = "cindrix-campaign";
export const CHARACTER_FORMAT = "cindrix-character";
export const RECORD_FORMAT_VERSION = 1;

/**
 * Universal envelope for a campaign or character. Game-neutral fields are in `data`; everything a game adapter owns
 * goes under `adapterData[adapterId]` untouched, so no adapter data is ever reinterpreted by the application.
 */
export interface RecordEnvelope<Kind extends string = string> {
  format: Kind;
  formatVersion: number;
  contractVersion: string;
  id: string;
  name: string;
  libraryId: string;
  libraryVersion: string;
  /** Profile the record was made for. Never rewritten by a migration. */
  profileId: string;
  createdAt: string;
  data: Record<string, unknown>;
  adapterData: Record<string, unknown>;
  /** Present when the record came from an older or foreign format. */
  legacy?: { format: string; formatVersion?: number; era?: string; migratedAt: string; note: string };
}
export type CampaignRecord = RecordEnvelope<typeof CAMPAIGN_FORMAT>;
export type CharacterRecord = RecordEnvelope<typeof CHARACTER_FORMAT>;

const err = (code: string, message: string): Diagnostic => ({ code, severity: "error", message });

export type ParseResult<T> = { ok: true; record: T; diagnostics: Diagnostic[] } | { ok: false; diagnostics: Diagnostic[] };

/** Read a record of the current format. Unknown newer format versions are refused, not guessed at. */
export function parseRecord<K extends string>(text: string, kind: K): ParseResult<RecordEnvelope<K>> {
  let raw: unknown;
  try {
    raw = JSON.parse(text);
  } catch {
    return { ok: false, diagnostics: [err("record.not-json", "That file is not valid JSON.")] };
  }
  const o = raw as Partial<RecordEnvelope<K>> | null;
  if (!o || typeof o !== "object" || o.format !== kind) return { ok: false, diagnostics: [err("record.wrong-format", `That file is not a ${kind} file.`)] };
  if (typeof o.formatVersion !== "number" || o.formatVersion > RECORD_FORMAT_VERSION) {
    return { ok: false, diagnostics: [err("record.newer-version", `This file is format version ${String(o.formatVersion)}; this build reads up to ${RECORD_FORMAT_VERSION}. Nothing was changed.`)] };
  }
  for (const f of ["id", "name", "libraryId", "libraryVersion", "profileId", "createdAt"] as const) {
    if (typeof o[f] !== "string" || !(o[f] as string)) return { ok: false, diagnostics: [err("record.missing-field", `Missing ${f}.`)] };
  }
  if (!o.data || typeof o.data !== "object" || !o.adapterData || typeof o.adapterData !== "object") return { ok: false, diagnostics: [err("record.missing-field", "Missing data or adapterData.")] };
  return { ok: true, record: o as RecordEnvelope<K>, diagnostics: [] };
}

export const serializeRecord = (r: RecordEnvelope): string => JSON.stringify(r, null, 2);

export function newRecord<K extends string>(kind: K, init: { id: string; name: string; libraryId: string; libraryVersion: string; profileId: string; createdAt: string; data?: Record<string, unknown>; adapterData?: Record<string, unknown> }): RecordEnvelope<K> {
  return { format: kind, formatVersion: RECORD_FORMAT_VERSION, contractVersion: CONTRACT_VERSION, data: {}, adapterData: {}, ...init };
}
