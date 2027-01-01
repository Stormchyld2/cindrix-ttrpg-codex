#!/usr/bin/env node
/**
 * Dependency boundary check. Universal packages must not import game packages or generated game data.
 * Add a package to UNIVERSAL when it becomes game-neutral; the list may only grow.
 */
import { existsSync, readFileSync, readdirSync, statSync } from "node:fs";
import { join, relative } from "node:path";

const root = new URL("..", import.meta.url).pathname;
const UNIVERSAL = ["packages/core", "packages/contracts", "packages/shared-ui/src", "packages/library-ui", "packages/services", "packages/studio", "packages/characters", "packages/economy", "packages/mechanics", "packages/dev-lab"];
/** Codex Studio works without the Dev Lab, so nothing it is made of may need it. */
const STUDIO = ["packages/core", "packages/contracts", "packages/shared-ui/src", "packages/library-ui", "packages/services", "packages/studio", "packages/characters", "packages/economy", "packages/mechanics"];
const FORBIDDEN = [/from\s+["']@blackbox\/(?!shared-ui)/, /import\(\s*["']@blackbox\//, /["'][^"']*\/generated\/[^"']*["']/, /BLACKBOX_PROTOCOL_DIR/];

const walk = (dir) => readdirSync(dir).flatMap((n) => {
  if (n === "node_modules" || n === "dist") return [];
  const p = join(dir, n);
  return statSync(p).isDirectory() ? walk(p) : /\.(ts|svelte|mjs|js|css)$/.test(n) ? [p] : [];
});

const problems = [];
for (const pkg of UNIVERSAL) {
  for (const file of walk(join(root, pkg))) {
    if (file.endsWith("boundary.test.ts")) continue;
    const text = readFileSync(file, "utf8");
    for (const re of FORBIDDEN) if (re.test(text)) problems.push(`${relative(root, file)}: matches ${re}`);
    if (STUDIO.includes(pkg) && /@cindrix\/dev-lab|dev_lab_call/.test(text)) problems.push(`${relative(root, file)}: Codex Studio must not need the Dev Lab`);
  }
}
// On Windows "./sound.svelte" finds Sound.svelte before sound.svelte.ts, so the build works on Linux only.
for (const top of ["packages", "apps"]) for (const pkg of readdirSync(join(root, top))) {
  const src = join(root, top, pkg, "src");
  if (!existsSync(src)) continue;
  const names = new Map(walk(src).map((f) => [f.toLowerCase(), f]));
  for (const [low, f] of names) if (low.endsWith(".svelte") && names.has(`${low}.ts`)) problems.push(`${relative(root, f)}: Windows cannot tell it from ${relative(root, names.get(`${low}.ts`))}`);
}
if (problems.length) {
  console.error("Boundary violations:\n" + problems.join("\n"));
  process.exit(1);
}
console.log(`Boundary check passed for ${UNIVERSAL.length} universal package(s).`);
