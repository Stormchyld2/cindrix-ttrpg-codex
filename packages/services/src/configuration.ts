/**
 * Layered configuration: Foundation, then game (and its era or edition), then campaign, then session. A later layer
 * changes a value only where the definition allows it. Every answer says where it came from.
 */
import type { Diagnostic, GameLibrary, GameProfile, ModuleDefinition } from "@cindrix/contracts";

export const LAYERS = ["foundation", "game", "campaign", "session"] as const;
export type LayerId = (typeof LAYERS)[number];
export const LAYER_LABEL: Record<LayerId | "default", string> = { default: "Default", foundation: "Foundation", game: "Game", campaign: "Campaign", session: "This session" };

export interface Setting {
  id: string;
  title: string;
  description?: string;
  type: "boolean" | "choice" | "number" | "text";
  choices?: { value: string; label: string }[];
  min?: number;
  max?: number;
  default: unknown;
  /** Layers that may set it. Empty means fixed. */
  changeableBy: readonly LayerId[];
}
export type LayerValues = Partial<Record<LayerId, Record<string, unknown>>>;

export interface Resolved {
  value: unknown;
  from: LayerId | "default";
  /** Every layer that says something, in order, with why it was not used if it was not. */
  trail: { layer: LayerId; value: unknown; problem?: string }[];
}

export function problemWith(s: Setting, value: unknown): string | undefined {
  switch (s.type) {
    case "boolean": return typeof value === "boolean" ? undefined : "is not on or off";
    case "text": return typeof value === "string" ? undefined : "is not text";
    case "choice": return s.choices?.some((c) => c.value === value) ? undefined : "is not one of the choices";
    case "number":
      if (typeof value !== "number" || !Number.isFinite(value)) return "is not a number";
      if (s.min !== undefined && value < s.min) return `is below ${s.min}`;
      if (s.max !== undefined && value > s.max) return `is above ${s.max}`;
  }
}

export function resolve(s: Setting, values: LayerValues): Resolved {
  const out: Resolved = { value: s.default, from: "default", trail: [] };
  for (const layer of LAYERS) {
    const own = values[layer];
    if (!own || !Object.hasOwn(own, s.id)) continue;
    const value = own[s.id];
    const problem = s.changeableBy.includes(layer) ? problemWith(s, value) : `may not be changed by the ${LAYER_LABEL[layer].toLowerCase()}`;
    out.trail.push({ layer, value, ...(problem ? { problem } : {}) });
    if (!problem) { out.value = value; out.from = layer; }
  }
  return out;
}

export interface Configuration { settings: Map<string, Resolved>; diagnostics: Diagnostic[] }

/** Resolve everything at once. Values for settings nobody defines are reported, kept where they are and not used. */
export function configure(settings: readonly Setting[], values: LayerValues): Configuration {
  const diagnostics: Diagnostic[] = [];
  const known = new Map(settings.map((s) => [s.id, s]));
  const out = new Map(settings.map((s) => [s.id, resolve(s, values)]));
  for (const [id, r] of out) for (const t of r.trail) if (t.problem) diagnostics.push({ code: "configuration.refused", severity: "warning", message: `${LAYER_LABEL[t.layer]}: "${known.get(id)!.title}" ${t.problem}. It was not used.`, where: id });
  for (const layer of LAYERS) for (const id of Object.keys(values[layer] ?? {})) if (!known.has(id)) diagnostics.push({ code: "configuration.unknown", severity: "info", message: `${LAYER_LABEL[layer]}: nothing here uses "${id}".`, where: id });
  return { settings: out, diagnostics };
}

export const moduleSetting = (id: string) => `module:${id}`;

/**
 * Optional rules modules as settings. Required ones are on and fixed, unavailable ones off and fixed. Optional ones are
 * off until a campaign or session turns them on.
 */
export function moduleSettings(modules: readonly ModuleDefinition[], profile: Pick<GameProfile, "modules"> | null): Setting[] {
  return modules.map((m) => {
    const state = profile ? (profile.modules[m.id] ?? "unavailable") : "optional";
    return { id: moduleSetting(m.id), title: m.title, ...(m.description ? { description: m.description } : {}), type: "boolean", default: state === "required", changeableBy: state === "optional" ? ["campaign", "session"] : [] };
  });
}
export const activeModules = (library: Pick<GameLibrary, "modules">, c: Configuration) => library.modules.filter((m) => c.settings.get(moduleSetting(m.id))?.value === true).map((m) => m.id);
