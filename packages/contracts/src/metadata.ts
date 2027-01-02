import type { Diagnostic } from "./version";

/** Library metadata contract, version 1 (docs/specs/LIBRARY-METADATA-V1.md). */
export const AUDIENCES = ["Player", "GM", "Shared"] as const;
export type Audience = (typeof AUDIENCES)[number];
export const STATUSES = ["Draft", "Proposed", "Approved", "Superseded", "Archived"] as const;
export type ApprovalStatus = (typeof STATUSES)[number];
/** What a document with a missing or invalid status is treated as. Never "Approved". */
export const UNCLASSIFIED = "Unclassified" as const;
export type EffectiveStatus = ApprovalStatus | typeof UNCLASSIFIED;

export interface DocumentMeta {
  id?: string;
  title?: string;
  game?: string;
  ruleset_version?: string;
  foundation_version?: string;
  module?: string;
  audience?: Audience;
  status?: ApprovalStatus;
  aliases: string[];
  tags: string[];
  source?: string;
  source_revision?: string;
  /** Unknown keys, kept as written. */
  extra: Record<string, unknown>;
}

export interface SectionMeta {
  audience?: Audience;
  status?: ApprovalStatus;
  module?: string;
  ruleset_version?: string;
  source?: string;
  source_revision?: string;
}

export type MetaMode = "working" | "published";

const ID = /^[a-z0-9][a-z0-9._-]*(:[a-z0-9][a-z0-9._-]*)*$/;
const KNOWN = ["id", "title", "game", "ruleset_version", "foundation_version", "module", "audience", "status", "aliases", "tags", "source", "source_revision"];
const REQUIRED_PUBLISHED = ["id", "title", "game", "audience", "status", "ruleset_version", "source", "source_revision"];

const diag = (code: string, severity: Diagnostic["severity"], message: string, where?: string): Diagnostic => ({ code, severity, message, where });

function pickEnum<T extends string>(raw: unknown, allowed: readonly T[], field: string, where: string | undefined, out: Diagnostic[]): T | undefined {
  if (raw === undefined || raw === null || raw === "") return undefined;
  if (typeof raw === "string") {
    if ((allowed as readonly string[]).includes(raw)) return raw as T;
    const ci = allowed.find((a) => a.toLowerCase() === raw.toLowerCase());
    if (ci) out.push(diag("meta.case-mismatch", "warning", `${field} "${raw}" differs only by case from "${ci}"; it is not accepted until corrected.`, where));
  }
  out.push(diag("meta.invalid-value", "error", `${field} ${JSON.stringify(raw)} is not one of ${allowed.join(", ")}.`, where));
  return undefined;
}

function strList(raw: unknown, field: string, where: string | undefined, out: Diagnostic[]): string[] {
  if (raw === undefined || raw === null) return [];
  if (Array.isArray(raw) && raw.every((x) => typeof x === "string")) return raw.map((x) => x.trim()).filter(Boolean);
  if (typeof raw === "string") return [raw.trim()].filter(Boolean);
  out.push(diag("meta.invalid-value", "error", `${field} must be a list of strings.`, where));
  return [];
}

function optString(raw: unknown, field: string, where: string | undefined, out: Diagnostic[]): string | undefined {
  if (raw === undefined || raw === null || raw === "") return undefined;
  // Versions are often written unquoted in YAML and arrive as numbers: accept, but say so.
  if (typeof raw === "number") {
    out.push(diag("meta.invalid-value", "warning", `${field} was a number (${raw}); quote it so it stays a string.`, where));
    return String(raw);
  }
  if (typeof raw === "string") return raw;
  out.push(diag("meta.invalid-value", "error", `${field} must be a string.`, where));
  return undefined;
}

/** Validate already-parsed frontmatter. Never fabricates a value: absent stays absent. */
export function validateDocumentMeta(raw: unknown, mode: MetaMode, where?: string): { meta: DocumentMeta; diagnostics: Diagnostic[] } {
  const out: Diagnostic[] = [];
  const o: Record<string, unknown> = raw && typeof raw === "object" && !Array.isArray(raw) ? (raw as Record<string, unknown>) : {};
  if (raw !== undefined && raw !== null && o !== raw) out.push(diag("meta.invalid-value", "error", "Frontmatter must be a mapping.", where));
  const missing = (field: string, sev: Diagnostic["severity"]) => out.push(diag("meta.missing-field", sev, `Missing ${field}.`, where));

  const id = optString(o.id, "id", where, out);
  if (id !== undefined && !ID.test(id)) out.push(diag("meta.invalid-value", "error", `id "${id}" must be lowercase letters, digits, . _ - and ":" between parts.`, where));
  const meta: DocumentMeta = {
    id: id !== undefined && ID.test(id) ? id : undefined,
    title: optString(o.title, "title", where, out),
    game: optString(o.game, "game", where, out),
    ruleset_version: optString(o.ruleset_version, "ruleset_version", where, out),
    foundation_version: optString(o.foundation_version, "foundation_version", where, out),
    module: optString(o.module, "module", where, out),
    audience: pickEnum(o.audience, AUDIENCES, "audience", where, out),
    status: pickEnum(o.status, STATUSES, "status", where, out),
    aliases: strList(o.aliases, "aliases", where, out),
    tags: strList(o.tags, "tags", where, out),
    source: optString(o.source, "source", where, out),
    source_revision: optString(o.source_revision, "source_revision", where, out),
    extra: Object.fromEntries(Object.entries(o).filter(([k]) => !KNOWN.includes(k))),
  };
  const required = [...REQUIRED_PUBLISHED, ...(meta.game !== undefined && meta.game !== "foundation" ? ["foundation_version"] : [])];
  const sev: Diagnostic["severity"] = mode === "published" ? "error" : "warning";
  for (const f of required) if ((meta as unknown as Record<string, unknown>)[f] === undefined) missing(f, sev);
  if (meta.status === undefined) out.push(diag("meta.status-unclassified", mode === "published" ? "error" : "warning", "No valid status: treated as Unclassified, never as Approved.", where));
  return { meta, diagnostics: out };
}

/** The status every filter must use: a missing or invalid status is never Approved. */
export const effectiveStatus = (meta: { status?: ApprovalStatus }): EffectiveStatus => meta.status ?? UNCLASSIFIED;

const SECTION_KEYS = ["audience", "status", "module", "ruleset_version", "source", "source_revision"];

/** Parse `<!-- cindrix: audience=GM status=Proposed -->` (the text between the comment markers, after "cindrix:"). */
export function parseSectionMeta(comment: string, where?: string): { meta: SectionMeta; diagnostics: Diagnostic[] } {
  const out: Diagnostic[] = [];
  const meta: SectionMeta = {};
  for (const pair of comment.trim().split(/\s+/).filter(Boolean)) {
    const eq = pair.indexOf("=");
    const key = eq < 0 ? pair : pair.slice(0, eq);
    const value = eq < 0 ? "" : pair.slice(eq + 1);
    if (!SECTION_KEYS.includes(key)) {
      out.push(diag("meta.unknown-section-key", "warning", `Unknown section key "${key}".`, where));
      continue;
    }
    if (key === "audience") meta.audience = pickEnum(value, AUDIENCES, "audience", where, out);
    else if (key === "status") meta.status = pickEnum(value, STATUSES, "status", where, out);
    else (meta as Record<string, string>)[key] = value;
  }
  return { meta, diagnostics: out };
}

/**
 * A section's effective classification: its own values where given, otherwise the document's. Both are kept so the
 * UI can show a difference. A section never silently raises the document's status.
 */
export function resolveSectionMeta(doc: Pick<DocumentMeta, "audience" | "status" | "module">, section: SectionMeta) {
  const docStatus = effectiveStatus(doc);
  const status: EffectiveStatus = section.status ?? docStatus;
  return {
    audience: section.audience ?? doc.audience,
    status,
    module: section.module ?? doc.module,
    differsFromDocument: (section.audience !== undefined && section.audience !== doc.audience) || (section.status !== undefined && section.status !== docStatus) || (section.module !== undefined && section.module !== doc.module),
  };
}
