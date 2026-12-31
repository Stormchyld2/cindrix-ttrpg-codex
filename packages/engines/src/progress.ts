import type { Outcome } from "@cindrix/mechanics";

/**
 * Blackbox's own extended-task progress (R02 at the revision this data came from). The Foundation replaced it with
 * Universal Progress Tracking, so nothing universal may use this one.
 */
export function extendedProgress(outcome: Outcome): number {
  return { "critical-success": 4, exceptional: 3, strong: 2, standard: 1, failure: 0, "critical-failure": 0 }[outcome];
}
