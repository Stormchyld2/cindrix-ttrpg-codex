#!/usr/bin/env node
/**
 * Writes the notices of everything that is in the shipped program: npm packages the interface depends on, Rust crates of
 * the shell on Windows and Linux, and code, sounds and fonts taken into this repository.
 *
 *   node scripts/third-party.mjs          write apps/gm-command/public/THIRD-PARTY-NOTICES.txt
 *   node scripts/third-party.mjs --check  fail when a dependency changed since it was written
 */
import { createHash } from "node:crypto";
import { execFileSync } from "node:child_process";
import { existsSync, readFileSync, readdirSync, statSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const root = fileURLToPath(new URL("..", import.meta.url));
const at = join(root, "apps/gm-command/public/THIRD-PARTY-NOTICES.txt");
const shell = join(root, "apps/gm-command/src-tauri");
const text = (p) => readFileSync(p, "utf8").replace(/\r\n/g, "\n").trim();
const stamp = createHash("sha256").update(text(join(root, "package-lock.json"))).update(text(join(shell, "Cargo.lock"))).digest("hex").slice(0, 24);
if (process.argv.includes("--check")) {
  if (!existsSync(at) || !text(at).includes(`Dependencies ${stamp}`)) { console.error("Third-party notices are out of date. Run: node scripts/third-party.mjs"); process.exit(1); }
  console.log("Third-party notices match the dependencies.");
  process.exit(0);
}

const FILE = /^(licen[cs]e|copying|notice|unlicense|copyright|ofl)([-._].*)?$/i;
const texts = (dir) => {
  const out = [];
  for (const n of readdirSync(dir)) { const p = join(dir, n); if (FILE.test(n) && statSync(p).isFile()) out.push(text(p)); else if (/^licen[cs]es$/i.test(n) && statSync(p).isDirectory()) for (const m of readdirSync(p)) if (statSync(join(p, m)).isFile()) out.push(text(join(p, m))); }
  return [...new Set(out)];
};

const parts = new Map(); // name version → { name, licence, from, texts }
const missing = [];
const add = (key, licence, from, dir) => {
  if (parts.has(key)) return;
  const t = texts(dir);
  if (!t.length) missing.push(`${key} (${licence})`);
  parts.set(key, { key, licence: licence || "not stated", from, texts: t });
};

// npm: what the application needs to run, not what builds or tests it.
const seen = new Set();
const find = (name, from) => { for (let d = from; ; d = dirname(d)) { const p = join(d, "node_modules", name); if (existsSync(join(p, "package.json"))) return p; if (d === dirname(d)) return null; } };
const npm = (dir, own) => {
  if (seen.has(dir)) return;
  seen.add(dir);
  const p = JSON.parse(readFileSync(join(dir, "package.json"), "utf8"));
  const mine = /^@(blackbox|cindrix)\//.test(p.name ?? "");
  if (!own && !mine) add(`${p.name} ${p.version}`, typeof p.license === "string" ? p.license : p.license?.type, (typeof p.repository === "string" ? p.repository : p.repository?.url) ?? p.homepage ?? "", dir);
  for (const n of Object.keys(p.dependencies ?? {})) { const d = find(n, dir); if (d) npm(d); else missing.push(`${n}, needed by ${p.name}, is not installed`); }
};
npm(join(root, "apps/gm-command"), true);

// Rust: everything linked in, on both systems. Build tools and test helpers are not in the program.
for (const target of ["x86_64-pc-windows-msvc", "x86_64-unknown-linux-gnu"]) {
  const m = JSON.parse(execFileSync("cargo", ["metadata", "--format-version", "1", "--locked", "--filter-platform", target], { cwd: shell, maxBuffer: 1 << 28, encoding: "utf8" }));
  const by = new Map(m.packages.map((p) => [p.id, p])), nodes = new Map(m.resolve.nodes.map((n) => [n.id, n]));
  const go = [m.resolve.root], done = new Set();
  while (go.length) {
    const id = go.pop();
    if (done.has(id)) continue;
    done.add(id);
    const p = by.get(id);
    if (p.source) add(`${p.name} ${p.version}`, p.license ?? p.license_file, p.repository ?? "", dirname(p.manifest_path));
    for (const d of nodes.get(id).deps) if (d.dep_kinds.some((k) => k.kind === null)) go.push(d.pkg);
  }
}

const taken = text(join(root, "scripts/third-party-taken.txt"));
const list = [...parts.values()].sort((a, b) => a.key.localeCompare(b.key));
const groups = new Map();
for (const p of list) for (const t of p.texts) groups.set(t, [...(groups.get(t) ?? []), p.key]);
const line = "=".repeat(78);
const out = [
  "THIRD-PARTY NOTICES", "", "Cindrix Codex includes the software and material below, each under its own licence.", `Dependencies ${stamp}`, "", line, "TAKEN INTO THIS PROGRAM", line, "", taken, "", line, `SOFTWARE PACKAGES (${list.length})`, line, "",
  ...list.map((p) => `${p.key}  ${p.licence}${p.from ? `  ${p.from.replace(/^git\+/, "").replace(/\.git$/, "")}` : ""}${p.texts.length ? "" : "  (the package holds no licence file; its licence is the one named)"}`),
  "", ...[...groups].sort((a, b) => b[1].length - a[1].length).flatMap(([t, who]) => [line, who.join(", "), line, "", t, ""]),
].join("\n");
writeFileSync(at, `${out}\n`);
console.log(`${list.length} packages, ${groups.size} licence texts, ${Math.round(out.length / 1024)} KB`);
const strange = list.filter((p) => !/MIT|Apache|BSD|ISC|Zlib|Unicode|Unlicense|CC0|0BSD|BSL|MPL-2\.0|OFL/i.test(p.licence));
if (strange.length) console.log(`Look at: ${strange.map((p) => `${p.key} (${p.licence})`).join("; ")}`);
console.log(`Without a licence file: ${missing.length}\n  ${missing.join("\n  ")}`);
