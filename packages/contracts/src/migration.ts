import { CAMPAIGN_FORMAT, CHARACTER_FORMAT, type CampaignRecord, type CharacterRecord, newRecord } from "./records";
import type { Diagnostic } from "./version";

/** Legacy Blackbox file formats this build can read. They are wrapped, never reinterpreted. */
export const LEGACY_CAMPAIGN_APP = "blackbox-gm-command";
export const LEGACY_CHARACTER_FORMAT = "blackbox-character";
export const LEGACY_ADAPTER_ID = "blackbox";

export interface MigrationOptions {
  /** Library the record will belong to. */
  libraryId: string;
  libraryVersion: string;
  /** Maps a legacy era to a profile id. Unmapped eras keep their own id as the profile id, so nothing is converted. */
  profileForEra?: (era: string) => string | undefined;
  now: string;
  newId: () => string;
}

export type MigrationResult<T> =
  | { ok: true; record: T; /** The exact original text. Keep it as the backup before replacing anything. */ backup: string; diagnostics: Diagnostic[] }
  | { ok: false; /** Always the untouched original. */ backup: string; diagnostics: Diagnostic[] };

const fail = <T>(text: string, code: string, message: string): MigrationResult<T> => ({ ok: false, backup: text, diagnostics: [{ code, severity: "error", message }] });

function eraOf(obj: unknown): string {
  const e = (obj as { era?: unknown } | null)?.era;
  return typeof e === "string" && e ? e : "unknown";
}

/**
 * Wrap a legacy Blackbox GM Command campaign file. The legacy content is stored byte-for-byte as parsed JSON under
 * adapterData.blackbox; the era is recorded and used as the profile id (or mapped by the caller) but never converted.
 */
export function migrateLegacyCampaign(text: string, o: MigrationOptions): MigrationResult<CampaignRecord> {
  let raw: unknown;
  try {
    raw = JSON.parse(text);
  } catch {
    return fail(text, "migrate.not-json", "The file is not valid JSON; nothing was changed.");
  }
  const f = raw as { app?: unknown; version?: unknown; campaign?: unknown } | null;
  if (!f || f.app !== LEGACY_CAMPAIGN_APP || !f.campaign || typeof f.campaign !== "object") return fail(text, "migrate.unrecognized", "The file is not a supported Blackbox GM Command campaign; nothing was changed.");
  const campaign = f.campaign as { id?: unknown; name?: unknown };
  const era = eraOf(f.campaign);
  const record = newRecord(CAMPAIGN_FORMAT, {
    id: typeof campaign.id === "string" && campaign.id ? campaign.id : o.newId(),
    name: typeof campaign.name === "string" && campaign.name ? campaign.name : "Imported campaign",
    libraryId: o.libraryId,
    libraryVersion: o.libraryVersion,
    profileId: o.profileForEra?.(era) ?? era,
    createdAt: o.now,
    adapterData: { [LEGACY_ADAPTER_ID]: f },
  });
  record.legacy = { format: LEGACY_CAMPAIGN_APP, formatVersion: typeof f.version === "number" ? f.version : undefined, era, migratedAt: o.now, note: "Wrapped unchanged. The era was recorded, not converted." };
  return { ok: true, record, backup: text, diagnostics: era === "unknown" ? [{ code: "migrate.era-unknown", severity: "warning", message: "The legacy campaign names no era; it is kept as 'unknown'." }] : [] };
}

export function migrateLegacyCharacter(text: string, o: MigrationOptions): MigrationResult<CharacterRecord> {
  let raw: unknown;
  try {
    raw = JSON.parse(text);
  } catch {
    return fail(text, "migrate.not-json", "The file is not valid JSON; nothing was changed.");
  }
  const f = raw as { format?: unknown; character?: { id?: unknown; name?: unknown; setting?: unknown } } | null;
  if (!f || f.format !== LEGACY_CHARACTER_FORMAT || !f.character || typeof f.character !== "object") return fail(text, "migrate.unrecognized", "The file is not a supported Blackbox character file; nothing was changed.");
  const c = f.character;
  const era = typeof c.setting === "string" ? c.setting : "unknown";
  const record = newRecord(CHARACTER_FORMAT, {
    id: typeof c.id === "string" && c.id ? c.id : o.newId(),
    name: typeof c.name === "string" && c.name ? c.name : "Imported character",
    libraryId: o.libraryId,
    libraryVersion: o.libraryVersion,
    profileId: o.profileForEra?.(era) ?? era,
    createdAt: o.now,
    adapterData: { [LEGACY_ADAPTER_ID]: f },
  });
  record.legacy = { format: LEGACY_CHARACTER_FORMAT, era, migratedAt: o.now, note: "Wrapped unchanged. The setting was recorded, not converted." };
  return { ok: true, record, backup: text, diagnostics: [] };
}

/** The original legacy file text of a migrated record, reconstructed exactly from what was wrapped. */
export function legacyPayload(record: CampaignRecord | CharacterRecord): unknown {
  return record.adapterData[LEGACY_ADAPTER_ID];
}
