import { type CapabilityId, isCapability, MECHANICAL_CAPABILITIES } from "./capabilities";
import { CONTRACT_VERSION, type Diagnostic, contractDiagnostic } from "./version";

/** Reference content. Field names match what the GM Screen renders. */
export interface ReferenceTable {
  columns: string[];
  align: ("left" | "right")[];
  rows: string[][];
}
export interface ReferenceList {
  ordered: boolean;
  items: string[];
}
export interface ReferenceSection {
  id: string;
  title: string;
  /** Rule or document code shown beside the title, if the game uses one. */
  rule: string;
  tables: ReferenceTable[];
  lists: ReferenceList[];
  quotes?: string[][];
  code?: { label: string; lines: string[] }[];
  notes: string[];
  /** Section-level source, if it differs from the panel's. */
  source?: string;
  /** Section-level classification where it differs from the panel's. */
  audience?: "Player" | "GM" | "Shared";
  status?: "Draft" | "Proposed" | "Approved" | "Superseded" | "Archived";
}
export interface ReferencePanel {
  id: string;
  title: string;
  source: { path: string; title: string };
  sections: ReferenceSection[];
}

export type ModuleState = "required" | "optional" | "unavailable";

export interface ModuleDefinition {
  id: string;
  title: string;
  description?: string;
}

export interface GameProfile {
  id: string;
  title: string;
  /** "playable" profiles can start campaigns and characters. "historical" ones are reference only. */
  status: "playable" | "historical";
  /** Capabilities that apply to this profile. Mechanical ones also need an adapter that provides them. */
  capabilities: CapabilityId[];
  /** State of each module for this profile. A module not listed is unavailable. */
  modules: Record<string, ModuleState>;
  /** Plain statements of what is not available and why, shown to the user. */
  limitations?: string[];
}

export interface GameLibrary {
  contractVersion: string;
  id: string;
  title: string;
  /** Version of this library's content. */
  version: string;
  foundationVersion?: string;
  /** Id of the adapter that supplies this library's mechanics, if any. Absent for data-only libraries. */
  adapter?: string;
  profiles: GameProfile[];
  modules: ModuleDefinition[];
  /** Panels shown on the GM Screen by default, in order. */
  panels: ReferencePanel[];
  /** Further reference panels that can be pinned or opened. */
  references: ReferencePanel[];
  /** Link template for "open the source": "{path}" is replaced. Absent means no link (everything works offline). */
  sourceLinkTemplate?: string;
  /** Provenance notes, for example the source revisions the content came from. */
  provenance?: string[];
  /** Short notice about the library as a whole, for example "synthetic test data". */
  notice?: string;
  /** True for libraries made for testing that contain no real mechanics. */
  synthetic?: boolean;
}

const d = (code: string, message: string, where: string, severity: Diagnostic["severity"] = "error"): Diagnostic => ({ code, severity, message, where });

function dupes(ids: string[]): string[] {
  const seen = new Set<string>();
  const out = new Set<string>();
  for (const id of ids) (seen.has(id) ? out : seen).add(id);
  return [...out];
}

/** Check a library against the contract. An empty library (no panels, no references) is valid. */
export function validateLibrary(lib: GameLibrary, supportedAdapters: readonly string[] = []): Diagnostic[] {
  const out: Diagnostic[] = [];
  const where = `library ${lib.id ?? "(no id)"}`;
  const c = contractDiagnostic(lib.contractVersion, where);
  if (c) out.push(c);
  if (!lib.id || !/^[a-z0-9][a-z0-9._-]*$/.test(lib.id)) out.push(d("library.invalid-id", "Library id must be lowercase letters, digits, . _ -.", where));
  if (!lib.title) out.push(d("library.missing-title", "Library needs a title.", where));
  if (!lib.version) out.push(d("library.missing-version", "Library needs a version.", where));
  const moduleIds = (lib.modules ?? []).map((m) => m.id);
  for (const id of dupes(moduleIds)) out.push(d("library.duplicate-id", `Duplicate module id "${id}".`, where));
  for (const id of dupes((lib.profiles ?? []).map((p) => p.id))) out.push(d("library.duplicate-id", `Duplicate profile id "${id}".`, where));
  for (const p of lib.profiles ?? []) {
    const pw = `${where} profile ${p.id}`;
    for (const cap of p.capabilities ?? []) if (!isCapability(cap)) out.push(d("profile.unknown-capability", `Unknown capability "${cap}".`, pw));
    for (const [m, state] of Object.entries(p.modules ?? {})) {
      if (!moduleIds.includes(m)) out.push(d("profile.unknown-module", `Profile refers to unknown module "${m}".`, pw));
      if (!["required", "optional", "unavailable"].includes(state)) out.push(d("profile.invalid-module-state", `Module "${m}" has invalid state "${state}".`, pw));
    }
    if (p.status !== "playable" && p.status !== "historical") out.push(d("profile.invalid-status", `Profile status must be playable or historical.`, pw));
    const needsAdapter = (p.capabilities ?? []).filter((cap) => MECHANICAL_CAPABILITIES.includes(cap));
    if (needsAdapter.length && !lib.adapter) {
      out.push(d("profile.capability-needs-adapter", `Mechanical capabilities (${needsAdapter.join(", ")}) need an adapter; this library declares none, so they will be unavailable.`, pw, "warning"));
    }
  }
  if (lib.adapter && !supportedAdapters.includes(lib.adapter)) {
    out.push(d("library.adapter-not-in-build", `Adapter "${lib.adapter}" is not compiled into this build; mechanical capabilities are unavailable.`, where, "warning"));
  }
  const panelIds = [...(lib.panels ?? []), ...(lib.references ?? [])].map((p) => p.id);
  for (const id of dupes(panelIds)) out.push(d("library.duplicate-id", `Duplicate reference panel id "${id}".`, where));
  for (const p of [...(lib.panels ?? []), ...(lib.references ?? [])]) {
    for (const id of dupes(p.sections.map((s) => s.id))) out.push(d("library.duplicate-id", `Duplicate section id "${id}" in panel "${p.id}".`, where));
  }
  return out;
}

export const emptyLibrary = (id = "empty", title = "Empty library"): GameLibrary => ({
  contractVersion: CONTRACT_VERSION,
  id,
  title,
  version: "0.0.0",
  profiles: [],
  modules: [],
  panels: [],
  references: [],
});

/** Capabilities that actually work for a profile in this build: the profile's list, minus mechanical ones without an adapter. */
export function effectiveCapabilities(profile: GameProfile, providedByAdapter: readonly CapabilityId[]): CapabilityId[] {
  return profile.capabilities.filter((c) => !MECHANICAL_CAPABILITIES.includes(c) || providedByAdapter.includes(c));
}

/** Source link for a path, or null when the library gives no template. */
export function sourceLink(lib: Pick<GameLibrary, "sourceLinkTemplate">, path: string): string | null {
  return lib.sourceLinkTemplate ? lib.sourceLinkTemplate.replace("{path}", encodeURI(path)) : null;
}
