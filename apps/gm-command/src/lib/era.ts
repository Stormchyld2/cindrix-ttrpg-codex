/**
 * The Blackbox settings. A setting belongs to a campaign, and only a campaign that plays Blackbox has one. Core is
 * history: it is kept so that older saves open unchanged, and offered only where it is already in use.
 */
export type EraId = "core" | "signal-lost" | "dead-zone";

export const ERAS: { id: EraId; label: string; full: string; playable: boolean }[] = [
  { id: "signal-lost", label: "Signal Lost", full: "Blackbox: Signal Lost", playable: true },
  { id: "dead-zone", label: "Dead Zone", full: "Blackbox: Dead Zone", playable: true },
  { id: "core", label: "Core (history, not playable)", full: "Blackbox Protocol Core (history)", playable: false },
];

export const isEra = (v: unknown): v is EraId => ERAS.some((e) => e.id === v);
export const eraInfo = (id: EraId) => ERAS.find((e) => e.id === id)!;
export const erasFor = (inUse: string) => ERAS.filter((e) => e.playable || e.id === inUse);
