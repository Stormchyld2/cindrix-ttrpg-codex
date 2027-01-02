// Prints the same table as `cargo run --example d100_table`, from a Codex checkout.
// Usage: node --experimental-strip-types compare-codex-d100.mts /path/to/codex
// Evidence only. Nothing in the Dev Lab build uses it, and it contains no Codex code.
import { pathToFileURL } from "node:url";

const checks = await import(pathToFileURL(`${process.argv[2]}/packages/engines/src/checks.ts`).href);
const names: Record<string, string> = {
  "critical-success": "critical success", exceptional: "exceptional success", strong: "strong success",
  standard: "standard success", failure: "failure", "critical-failure": "critical failure",
};
const out: string[] = [];
for (let t = 1; t <= 99; t++) for (let r = 1; r <= 100; r++) out.push(`${t},${r},${names[checks.resolveD100(r, t)]}`);
for (let base = -20; base <= 140; base++)
  for (const d of checks.DIFFICULTY)
    for (const helpers of [0, 1, 2])
      out.push(`${base},${d.label.toLowerCase()},${helpers},${checks.finalTarget({ base, difficulty: d.id, helpers })}`);
console.log(out.join("\n"));
