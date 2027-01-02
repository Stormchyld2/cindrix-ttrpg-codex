import { expect, test } from "vitest";
import { extendedProgress, finalTarget, hpLoss, injuryPenalty, injurySeverity, outcomeBands, resolveD100, stressBand, stressGained, thresholds, TRACKER_SIZES, turnModifier } from "./index";

test("a check: the ladder, helpers and the degrees of the Foundation", () => {
  // Resolution R02: skill 55, two helpers and a difficult task give 45.
  expect(finalTarget({ base: 55, difficulty: "difficult", helpers: 2 })).toBe(45);
  expect([1, 12, 30, 60, 61, 100].map((r) => resolveD100(r, 60))).toEqual(["critical-success", "exceptional", "strong", "standard", "failure", "critical-failure"]);
  expect(outcomeBands(60).reduce((n, b) => n + (b.range ? b.range[1] - b.range[0] + 1 : 0), 0)).toBe(100);
});
test("extended tasks use Universal Progress Tracking, not the older amounts", () => {
  expect((["failure", "standard", "strong", "exceptional", "critical-success"] as const).map(extendedProgress)).toEqual([0, 1, 1, 2, 2]);
  expect(Object.values(TRACKER_SIZES)).toEqual([4, 6, 8, 12]);
});
test("harm, injury and stress", () => {
  expect(hpLoss({ d20: 11, profile: "high", outcome: "strong", armor: 2 })).toBe(4);
  expect(injuryPenalty(injurySeverity(4))).toBe(-20);
  const t = thresholds(51);
  expect(t).toEqual({ strained: 26, pressured: 51, overwhelmed: 76 });
  expect(stressBand(51, t)).toBe("pressured");
  expect(stressGained("moderate", "standard")).toBe(5);
  expect([60, 58, 49].map(turnModifier)).toEqual([1, 0, -1]);
});
