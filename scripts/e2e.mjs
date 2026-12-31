#!/usr/bin/env node
/**
 * Drives the real, built Codex against a real vault, with no mocks.
 *
 *   node scripts/e2e.mjs <codex executable> <vault folder> [folder for screenshots]
 *
 * Linux needs WebKitWebDriver, wmctrl and a display with a window manager; Windows needs msedgedriver (found through EDGEWEBDRIVER).
 * The vault is only read, and the script fails if it changed. Application data goes to a temporary folder.
 */
import { execFileSync, spawn } from "node:child_process";
import { createHash } from "node:crypto";
import { mkdirSync, mkdtempSync, readFileSync, readdirSync, rmSync, statSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";

const [exe, vault, shots] = process.argv.slice(2).map((a) => resolve(a));
if (!exe || !vault) { console.error("usage: e2e.mjs <executable> <vault> [screenshots]"); process.exit(2); }
const windows = process.platform === "win32";
const data = mkdtempSync(join(tmpdir(), "codex-e2e-"));
const env = { ...process.env, CINDRIX_CODEX_DATA_DIR: join(data, "app"), CINDRIX_CODEX_NO_DIALOGS: "1", TAURI_AUTOMATION: "true", TAURI_WEBVIEW_AUTOMATION: "true", XDG_DATA_HOME: join(data, "xdg"), WEBVIEW2_USER_DATA_FOLDER: join(data, "webview") };
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
const assert = (ok, what) => { if (!ok) throw new Error(`FAILED: ${what}`); console.log(`  ok  ${what}`); };
const record = () => JSON.parse(readFileSync(join(env.CINDRIX_CODEX_DATA_DIR, "session.json"), "utf8")).data;
const log = () => readFileSync(join(env.CINDRIX_CODEX_DATA_DIR, "logs", "codex.log"), "utf8");

function fingerprint(dir) {
  const h = createHash("sha256");
  const walk = (d) => { for (const n of readdirSync(d).sort()) { const p = join(d, n), s = statSync(p); if (s.isDirectory()) walk(p); else h.update(p).update(String(s.mtimeMs)).update(readFileSync(p)); } };
  walk(dir);
  return h.digest("hex");
}

const port = 9515;
const driver = windows
  ? spawn(join(process.env.EDGEWEBDRIVER ?? "", "msedgedriver.exe"), [`--port=${port}`], { env, stdio: "ignore" })
  : spawn("WebKitWebDriver", [`--port=${port}`], { env, stdio: "ignore" });
driver.on("error", (e) => { console.error(`WebDriver did not start: ${e.message}`); process.exit(2); });

async function call(method, path, body) {
  const r = await fetch(`http://127.0.0.1:${port}${path}`, { method, body: body && JSON.stringify(body), headers: { "content-type": "application/json" } });
  const { value } = await r.json();
  if (!r.ok) throw new Error(`${method} ${path}: ${value?.error} ${value?.message}`);
  return value;
}
async function launch() {
  const caps = windows ? { browserName: "webview2", "ms:edgeOptions": { binary: exe, args: [], webviewOptions: {} } } : { "webkitgtk:browserOptions": { binary: exe, args: [] } };
  const { sessionId } = await call("POST", "/session", { capabilities: { alwaysMatch: caps } });
  const s = `/session/${sessionId}`;
  const js = (script, ...args) => call("POST", `${s}/execute/sync`, { script, args });
  const app = {
    js,
    async until(what, script, ...args) {
      for (let i = 0; i < 300; i++) { const v = await js(script, ...args).catch(() => null); if (v) return v; await sleep(100); }
      await app.shot("failure");
      throw new Error(`FAILED: waited 30 s for ${what}`);
    },
    find: (css) => app.until(css, "return document.querySelector(arguments[0]) !== null", css),
    async element(css) { await app.find(css); return Object.values(await call("POST", `${s}/element`, { using: "css selector", value: css }))[0]; },
    async click(css) { await call("POST", `${s}/element/${await app.element(css)}/click`, {}); },
    async type(css, text) { const e = await app.element(css); await call("POST", `${s}/element/${e}/clear`, {}); await call("POST", `${s}/element/${e}/value`, { text }); },
    text: (css) => js("return document.querySelector(arguments[0])?.textContent ?? ''", css),
    size: (width, height) => call("POST", `${s}/window/rect`, { width, height }),
    async shot(name) { if (!shots) return; mkdirSync(shots, { recursive: true }); writeFileSync(join(shots, `${name}.png`), Buffer.from(await call("GET", `${s}/screenshot`), "base64")); },
    end: () => call("DELETE", s).catch(() => {}),
  };
  return app;
}
/** Ask the window to close the way the title bar's button does. WebDriver's own close would just end the process. */
function closeWindow() {
  if (windows) execFileSync("powershell", ["-NoProfile", "-Command", "$p = Get-Process cindrix-ttrpg-codex | Where-Object MainWindowHandle -ne 0; if (!$p.CloseMainWindow()) { exit 1 }"], { stdio: "inherit" });
  else execFileSync("wmctrl", ["-F", "-c", "Cindrix Codex"], { stdio: "inherit" });
}
const T = (id) => `[data-testid="${id}"]`;

let app;
let code = 0;
try {
  const before = fingerprint(vault);
  for (let i = 0; ; i++) {
    const ready = await call("GET", "/status").then((s) => s.ready, (e) => { if (i >= 150) throw new Error(`WebDriver does not answer: ${e.cause?.message ?? e.message}`); });
    if (ready) break;
    await sleep(100);
  }
  console.log("First start");
  app = await launch();
  await app.find(T("dashboard"));
  assert((await app.js(`return [...document.querySelectorAll('[data-testid^="nav-group-"]')].map((e) => e.getAttribute("aria-expanded")).join()`)).replace(/false,?/g, "") === "", "the Dashboard opens first, with every navigation category closed");
  await app.shot("0-dashboard");
  await app.click(T("nav-group-campaign"));
  await app.click(T("nav-campaign"));
  await app.type(T("campaign-name"), "Glass Harbour");
  await app.shot("0-campaign");
  await app.click(T("nav-group-rules"));
  await app.click(T("nav-library"));
  await app.type(T("library-path"), vault);
  const t = Date.now();
  await app.click(T("library-open"));
  await app.find(T("library-title"));
  console.log(`      vault open after ${Date.now() - t} ms`);
  assert((await app.text(T("library-title"))) === "Cindrix TTRPG Foundation", "the Foundation is recognised");
  await app.find(`${T("library-document")}[data-path="README.md"]`);
  await app.shot("1-open");

  await app.click(T("library-tab-vault"));
  const facts = await app.text('.side dl');
  assert(/Read only/.test(facts) && /\d{3} documents/.test(facts), `read only, with every document counted (${facts.match(/\d+ documents/)?.[0]})`);
  await app.shot("2-vault");
  await app.type(T("library-search"), "sustained spell");
  assert(/In modules that are off:.*Magic/.test(await app.until("modules that are off", `return document.querySelector('${T("library-modules-off")}')?.textContent`)), "rules of an optional module that is off are left out, and the search says so");
  await app.click(T("module:E04-MAGIC"));
  await app.find(`${T("library-hit")}[data-path="Rules and Mechanics/Magic.md"]`);
  assert(true, "turning the module on brings its rules into the search");
  await app.click(T("library-tab-links"));

  await app.type(T("library-search"), "carry capacity");
  await app.find(`${T("library-hit")}[data-path="Rules and Mechanics/Inventory Rules.md"]`);
  assert(!(await app.js(`return [...document.querySelectorAll('${T("library-hit")}')].some((e) => e.dataset.path.startsWith("Archive/"))`)), "search shows no archived rule");
  assert(/\d+ more in material that is not current/.test(await app.text(T("library-count"))), "search says what it left out");
  await app.click(`${T("library-hit")}[data-path="Rules and Mechanics/Inventory Rules.md"]`);
  await app.find(`${T("library-document")}[data-path="Rules and Mechanics/Inventory Rules.md"]`);
  assert(await app.until("the heading in view", `const r = document.querySelector('#sec-f17a-carry-capacity-weight-classes-and-encumbrance')?.getBoundingClientRect(); return r && r.top > 0 && r.top < innerHeight`), "a result opens at its heading");
  await app.shot("3-result");

  const link = await app.js(`const a = document.querySelector('${T("library-document")} a[data-doc]:not([data-doc="Rules and Mechanics/Inventory Rules.md"])'); a.id = "e2e-link"; return a.dataset.doc`);
  await app.click("#e2e-link");
  await app.find(`${T("library-document")}[data-path="${link}"]`);
  assert(true, `a link opens its document (${link})`);
  await app.click(T("library-tab-links"));
  assert(await app.until("backlinks", `return document.querySelectorAll('${T("library-backlink")}').length`), "documents that link here are listed");
  await app.click(T("library-back"));
  await app.find(`${T("library-document")}[data-path="Rules and Mechanics/Inventory Rules.md"]`);
  assert(true, "back returns to the previous document");

  await app.click(T("library-everything"));
  await app.type(T("library-search"), "Blackbox Superseded Passages");
  await app.click(`${T("library-hit")}[data-path^="Archive/"]`);
  assert(/not in force/.test(await app.until("banner", `return document.querySelector('${T("library-banner")}')?.textContent`)), "an archived document says it is not in force");
  assert(await app.js(`const r = document.querySelector('${T("library-banner")}').getBoundingClientRect(); return r.top >= 0 && r.bottom <= innerHeight`), "and says so in view, wherever it was opened");
  await app.shot("4-archived");
  await app.click(T("library-back"));
  await app.find(`${T("library-document")}[data-path="Rules and Mechanics/Inventory Rules.md"]`);

  for (const [w, h] of [[1024, 640], [1600, 900]]) {
    await app.size(w, h); await sleep(400);
    const wide = await app.js(`const out = []; for (const e of document.querySelectorAll('${T("library")} *')) if (e.tagName !== "INPUT" && e.scrollWidth > e.clientWidth + 1 && e.clientWidth && getComputedStyle(e).display !== "inline") out.push(e.tagName + "." + e.className + " " + e.scrollWidth + ">" + e.clientWidth + " " + e.textContent.slice(0, 40)); return out.slice(0, 5)`);
    assert(wide.length === 0, `nothing is cut off sideways at ${w}x${h} ${wide.join(" | ")}`);
    await app.shot(`5-${w}`);
  }

  console.log("Close the window, then start again");
  closeWindow();
  for (let i = 0; i < 100 && record().phase !== "closed"; i++) await sleep(100);
  assert(record().phase === "closed", "closing the window ends the program cleanly");
  await app.end();
  // The web view's own storage is lost, as after a damaged or cleared profile. The files must bring everything back.
  for (const d of [env.XDG_DATA_HOME, env.WEBVIEW2_USER_DATA_FOLDER]) for (let i = 0; ; i++) { try { rmSync(d, { recursive: true, force: true }); break; } catch (e) { if (i > 50) throw e; await sleep(200); } }
  app = await launch();
  assert((await app.until("the campaign", `return document.querySelector('${T("dash-campaign")}')?.textContent`)) === "Glass Harbour", "the campaign comes back from its file after the program's storage was lost");
  assert(/brought back from its files/.test(await app.text(T("notices"))), "and a notice says so");
  await app.find(T("dash-library"));
  await app.shot("6-dashboard");
  await app.js(`for (const b of document.querySelectorAll('${T("notices")} button')) b.click()`);
  if (await app.js(`return !document.querySelector('${T("nav-library")}')`)) await app.click(T("nav-group-rules"));
  await app.click(T("nav-library"));
  await app.click(T("library-tab-vault"));
  assert(await app.js(`return document.querySelector('${T("module:E04-MAGIC")}').checked`), "the campaign's module choice is kept");
  await app.find(`${T("library-document")}[data-path="Rules and Mechanics/Inventory Rules.md"]`);
  assert((await app.text(T("library-title"))) === "Cindrix TTRPG Foundation", "the vault and document are back after a restart");
  assert(/last-end=Clean/.test(log().split("\n").filter((l) => / start /.test(l)).at(-1)), "the restart knows the last run closed properly");
  await app.shot("6-restored");

  assert(!/ error /.test(log()), "the log has no errors");
  assert(fingerprint(vault) === before, "the vault was not changed");
  console.log("PASSED");
} catch (e) {
  code = 1;
  console.error(e.message);
  try { console.error(log().split("\n").slice(-30).join("\n")); } catch {}
} finally {
  await app?.end();
  driver.kill();
  await sleep(300);
  try { rmSync(data, { recursive: true, force: true }); } catch {}
}
process.exit(code);
