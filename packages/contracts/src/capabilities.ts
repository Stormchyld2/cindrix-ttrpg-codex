/** Capabilities of the Codex workstation (owner decision D1). A game profile decides which apply. */
export const CAPABILITIES = [
  "dashboard",
  "rules-library",
  "gm-screen",
  "campaign",
  "sessions",
  "character-studio",
  "worldbuilding-wiki",
  "npcs-factions",
  "encounters",
  "maps-handouts",
  "calendar-timeline",
  "dice-tray",
  "notes",
  "finance-inventory",
  "synchronization",
  "print-export",
  "settings",
] as const;

export type CapabilityId = (typeof CAPABILITIES)[number];
export const isCapability = (v: unknown): v is CapabilityId => (CAPABILITIES as readonly unknown[]).includes(v);

/**
 * Capabilities that need no game mechanics and are available to every library, including an empty or data-only one.
 * Everything else that touches mechanics (character progression, combat, finance, inventory) needs a game adapter.
 */
export const UNIVERSAL_CAPABILITIES: readonly CapabilityId[] = [
  "dashboard",
  "rules-library",
  "gm-screen",
  "campaign",
  "sessions",
  "worldbuilding-wiki",
  "npcs-factions",
  "maps-handouts",
  "calendar-timeline",
  "notes",
  "print-export",
  "settings",
];

/** Capabilities whose mechanical behavior must come from a game adapter. */
export const MECHANICAL_CAPABILITIES: readonly CapabilityId[] = CAPABILITIES.filter((c) => !UNIVERSAL_CAPABILITIES.includes(c));
