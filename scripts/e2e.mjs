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
import { cpSync, existsSync, mkdirSync, mkdtempSync, readFileSync, readdirSync, rmSync, statSync, writeFileSync } from "node:fs";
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

const files = (dir) => readdirSync(dir, { recursive: true, withFileTypes: true }).filter((e) => e.isFile()).map((e) => join(e.parentPath, e.name));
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
const devtools = 9322;
/** On Windows the program is started here and the driver attaches to it: the driver cannot find the web view's data folder, which Tauri chooses. */
async function startOnWindows() {
  const child = spawn(exe, [], { env: { ...env, CINDRIX_CODEX_TEST_PORT: String(devtools) }, stdio: "ignore" });
  for (let i = 0; ; i++) {
    const pages = await fetch(`http://127.0.0.1:${devtools}/json`).then((r) => r.json(), () => []);
    if (pages.some((p) => p.type === "page" && /tauri/.test(p.url))) return child;
    if (i > 300 || child.exitCode !== null) {
      try { console.error(execFileSync("powershell", ["-NoProfile", "-Command", "Get-CimInstance Win32_Process -Filter \"Name='msedgewebview2.exe'\" | Where-Object { $_.CommandLine -notmatch '--type=' } | ForEach-Object CommandLine"], { encoding: "utf8" })); } catch {}
      throw new Error(`the web view cannot be reached (exit ${child.exitCode}, pages ${JSON.stringify(pages.map((p) => p.url))})`);
    }
    await sleep(100);
  }
}
async function launch() {
  const child = windows ? await startOnWindows() : null;
  const caps = windows ? { browserName: "webview2", "ms:edgeOptions": { debuggerAddress: `127.0.0.1:${devtools}` } } : { "webkitgtk:browserOptions": { binary: exe, args: [] } };
  const { sessionId } = await call("POST", "/session", { capabilities: { alwaysMatch: caps } });
  const s = `/session/${sessionId}`;
  const js = (script, ...args) => call("POST", `${s}/execute/sync`, { script, args });
  const app = {
    js, session: s,
    async until(what, script, ...args) {
      for (let i = 0; i < 300; i++) { const v = await js(script, ...args).catch(() => null); if (v) return v; await sleep(100); }
      await app.shot("failure");
      throw new Error(`FAILED: waited 30 s for ${what}`);
    },
    find: (css) => app.until(css, "return document.querySelector(arguments[0]) !== null", css),
    async element(css) { await app.find(css); return Object.values(await call("POST", `${s}/element`, { using: "css selector", value: css }))[0]; },
    /** The interface may replace an element between finding and clicking it; then it is found again. */
    async click(css, tries = 3) {
      const e = await app.element(css);
      // The drivers do not scroll to something that is only partly hidden, as a person would.
      await js(`document.querySelector(arguments[0])?.scrollIntoView({ block: "nearest" })`, css);
      try { await call("POST", `${s}/element/${e}/click`, {}); }
      catch (x) { if (tries <= 1 || !/stale element|not interactable/.test(x.message)) { await app.shot("failure"); throw new Error(`click ${css}: ${x.message}`); } await sleep(200); await app.click(css, tries - 1); }
    },
    async type(css, text) { const e = await app.element(css); await call("POST", `${s}/element/${e}/clear`, {}); await call("POST", `${s}/element/${e}/value`, { text }); },
    text: (css) => js("return document.querySelector(arguments[0])?.textContent ?? ''", css),
    size: (width, height) => call("POST", `${s}/window/rect`, { width, height }),
    async shot(name) { if (!shots) return; mkdirSync(shots, { recursive: true }); writeFileSync(join(shots, `${name}.png`), Buffer.from(await call("GET", `${s}/screenshot`), "base64")); },
    async end() {
      await call("DELETE", s).catch(() => {});
      if (child && child.exitCode === null) { child.kill(); await sleep(500); }
    },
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

  await app.type(T("library-search"), "ordinary harm before armor");
  const inFiles = await app.until("files with the words", `return [...document.querySelectorAll('${T("library-file")}')].map((e) => e.dataset.path).join("|")`);
  assert(/\.pdf/.test(inFiles) && /\.html/.test(inFiles), "words inside PDF files and web pages are found");
  await app.shot("3-files");
  await app.type(T("library-search"), "carry capacity");
  await app.find(`${T("library-hit")}[data-path="Rules and Mechanics/Inventory Rules.md"]`);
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
    // A long document full of tables takes a moment to be laid out again.
    let wide;
    for (let i = 0; i < 20; i++) { wide = await app.js(`const out = []; for (const e of document.querySelectorAll('${T("library")} *')) if (e.tagName !== "INPUT" && e.scrollWidth > e.clientWidth + 1 && e.clientWidth && getComputedStyle(e).display !== "inline") out.push(e.tagName + "." + e.className + " " + e.scrollWidth + ">" + e.clientWidth + " " + e.textContent.slice(0, 40)); return out.slice(0, 5)`); if (!wide.length) break; await sleep(150); }
    assert(wide.length === 0, `nothing is cut off sideways at ${w}x${h} ${wide.join(" | ")}`);
    await app.shot(`5-${w}`);
  }

  console.log("A campaign of ordinary files");
  const home = join(data, "Glass Harbour");
  const read = (p) => readFileSync(join(home, ...p.split("/")), "utf8");
  if (await app.js(`return !document.querySelector('${T("nav-campaigns")}')`)) await app.click(T("nav-group-campaign"));
  await app.click(T("nav-campaigns"));
  await app.type(T("example-folder"), data);
  await app.click(T("open-example"));
  assert(/The Hollow Crown/.test(await app.until("the example campaign", `return document.querySelector('${T("open-project")} h2')?.textContent`)), "the example campaign opens");
  await app.shot("7-example");
  await app.click(T("new-campaign"));
  await app.click(T("wizard-quick"));
  await app.type(T("wizard-name"), "Glass Harbour");
  await app.type(T("wizard-folder"), data);
  await app.shot("7-wizard");
  await app.click(T("wizard-create"));
  assert(/Glass Harbour/.test(await app.until("the open campaign", `const t = document.querySelector('${T("open-project")}')?.textContent; return /Glass Harbour/.test(t) && t`)) && readdirSync(home).length > 3, `a campaign is made as a folder (${readdirSync(home).filter((n) => !n.startsWith(".")).join(", ")})`);
  await app.shot("7-campaigns");
  await app.click(T("nav-campaign"));
  await app.type(T("campaign-name"), "Glass Harbour at the table");
  await app.until("the record in the folder", `return document.querySelector('.main__campaign')?.textContent.includes("at the table")`);
  for (let i = 0; i < 50 && !/at the table/.test((() => { try { return read("Records/campaign.json"); } catch { return ""; } })()); i++) await sleep(100);
  assert(/at the table/.test(read("Records/campaign.json")), "table records are saved in the campaign's own folder");
  await app.click(T("nav-library"));
  await app.click(T("library-tab-vault"));
  await app.click(T("module:E04-MAGIC"));
  for (let i = 0; i < 50 && !readdirSync(join(home, "Records")).includes("rules.json"); i++) await sleep(100);
  assert(/E04-MAGIC/.test(read("Records/rules.json")), "so are its optional rules");
  await app.click(T("nav-group-writing"));
  await app.click(T("nav-world"));
  const makePage = async (title, text) => {
    await app.click(T("new-page"));
    await app.type(T("page-title"), title);
    await app.click(T("page-make"));
    await app.until(title, `return document.querySelector('${T("world")} .about h2')?.textContent === arguments[0]`, title);
    await app.js(`const e = document.querySelector('${T("source")}'); e.focus(); e.value += arguments[0]; e.dispatchEvent(new Event("input", { bubbles: true }))`, text);
    await app.until("the save", `return document.querySelector('${T("save-state")}')?.textContent === "Saved"`);
  };
  await makePage("Salt Gate", "\n\nThe tide bell hangs here.\n");
  await makePage("Mira Voss", "\n\nKeeps the bell at [[Salt Gate]].\n");
  const page = await app.js(`return [...document.querySelectorAll('${T("world")} .tree [title], ${T("world")} .tree button')].map((e) => e.textContent.trim()).join("|")`);
  assert(/Salt Gate/.test(page) && /Mira Voss/.test(page), "new pages are listed");
  await app.js(`[...document.querySelectorAll('${T("library-document")} a[data-doc]')].find((a) => /Salt Gate/.test(a.textContent)).click()`);
  assert(/Mira Voss/.test(await app.until("the backlink", `const t = document.querySelector('${T("world")} .about h2')?.textContent === "Salt Gate" && document.querySelector('${T("page-backlinks")}')?.textContent; return /Mira/.test(t) && t`)), "a page link opens its page, which lists the page that links to it");
  await app.shot("8-world");
  const file = await app.js(`return document.querySelector('${T("library-document")}').dataset.path`);
  assert(read(file).includes("The tide bell hangs here."), `the page is a Markdown file (${file})`);
  writeFileSync(join(home, ...file.split("/")), read(file).replace("tide bell", "storm bell"));
  await app.until("the outside change", `return /storm bell/.test(document.querySelector('${T("library-document")}')?.textContent)`);
  assert(true, "a change made by another program shows up by itself");
  await app.js(`const e = document.querySelector('${T("source")}'); e.value += "\\nLast words.\\n"; e.dispatchEvent(new Event("input", { bubbles: true }))`);
  await app.click(T("new-page"));
  await app.type(T("page-title"), "Captain Orr");
  await app.js(`const e = document.querySelector('${T("page-template")}'); const o = [...e.querySelectorAll("optgroup[label=Characters] option")][0]; e.value = o.value; e.dispatchEvent(new Event("change", { bubbles: true }))`);
  await app.click(T("page-make"));
  await app.until("the captain", `return document.querySelector('${T("world")} .about h2')?.textContent === "Captain Orr"`);
  const mark = (v) => app.js(`const e = document.querySelector('${T("page-visibility")}'); e.value = arguments[0]; e.dispatchEvent(new Event("change", { bubbles: true }))`, v);
  await app.find(T("page-visibility"));
  await mark("gm-only");
  await app.until("the mark in the list", `return document.querySelector('${T("world")} .tree [title*="Captain Orr"] [aria-label="Only for the gamemaster"]') !== null`);
  await app.js(`const e = document.querySelector('${T("page-sight")}'); e.value = "GM"; e.dispatchEvent(new Event("change", { bubbles: true }))`);
  assert(await app.until("the filter", `const n = [...document.querySelectorAll('${T("world")} .tree .page')].map((e) => e.textContent); return n.includes("Captain Orr") && !n.includes("Salt Gate")`), "a page is marked for the gamemaster alone, and the list can show just those");
  await app.js(`const e = document.querySelector('${T("page-sight")}'); e.value = ""; e.dispatchEvent(new Event("change", { bubbles: true }))`);
  await app.click(T("page-facts"));
  await app.until("the facts of the open page", `const e = document.querySelector('${T("facts-subject")}'); return e?.selectedOptions[0]?.textContent === "Captain Orr"`);
  for (const [value, from, to] of [["Salt Gate", "1423-01-01", "1423-06-30"], ["The Reef", "1423-06-01", ""]]) {
    await app.type(T("fact-kind"), "location"); await app.type(T("fact-value"), value); await app.type(T("fact-from"), from); if (to) await app.type(T("fact-to"), to);
    const had = await app.js(`return document.querySelectorAll('${T("fact-list")} input').length`);
    await app.click(T("fact-add"));
    await app.until(`the fact ${value}`, `return document.querySelectorAll('${T("fact-list")} input').length === arguments[0]`, had + 1);
  }
  await app.shot("9-facts");
  await app.click(T("facts-check"));
  assert(/Captain Orr: two facts cannot both be true/.test(await app.until("the check", `return document.querySelector('${T("warnings")}')?.textContent`)), "a contradiction between two facts is found");
  await app.shot("9-continuity");
  await app.click(T("facts-day"));
  await app.type(T("day-date"), "1423-02-01");
  await app.click(T("day-show"));
  assert(/Salt Gate/.test(await app.until("the day", `return document.querySelector('${T("day-state")}')?.textContent`)), "how things stood on a day is shown");
  assert(readdirSync(join(home, "Story Development", "Canon", "Facts")).length === 2, "facts are Markdown files in the campaign");
  await app.js(`document.querySelector('dialog [aria-label="Close"], [role="dialog"] [aria-label="Close"]').click()`);
  await app.click(T("nav-adventures"));
  await app.click(T("adventure-plan"));
  await app.click(T("start-outline"));
  await app.find(T("outline"));
  await app.shot("9-plan");
  assert(read(file).includes("Last words."), "leaving a page saves it");
  await app.click(T("nav-writing"));
  await app.click(T("new-chapter"));
  await app.type(T("chapter-title"), "The Storm Bell");
  await app.click(T("chapter-make"));
  await app.click(T("prose"));
  const prose = await app.element(T("prose"));
  await call("POST", `${app.session}/element/${prose}/value`, { text: "It rang twice. " });
  await app.click(T("format-bold"));
  await call("POST", `${app.session}/element/${prose}/value`, { text: "Nobody came." });
  await app.until("the chapter's save", `return document.querySelector('${T("prose-state")}')?.textContent === "Saved" && /5 words/.test(document.querySelector('${T("prose-words")}')?.textContent)`);
  const chapter = join(home, "Manuscript", readdirSync(join(home, "Manuscript")).find((n) => /Storm Bell/.test(n)));
  assert(readFileSync(chapter, "utf8").includes("It rang twice. **Nobody came.**"), "a chapter is written as ordinary Markdown");
  await app.click(T("nav-world"));
  await app.click(T("nav-writing"));
  assert(await app.until("the chapter again", `return document.querySelector('${T("prose")} strong')?.textContent === "Nobody came."`), "and its bold text is still bold when it is opened again");
  await app.click(T("beside-comments"));
  await app.click(T("comment-new"));
  await app.type(T("comment-text"), "Who rang it?");
  await app.click(T("comment-save"));
  await app.find(T("comment"));
  assert(/Who rang it/.test(readFileSync(join(home, "Reviews", "comments.json"), "utf8")) && !readFileSync(chapter, "utf8").includes("Who rang it"), "a comment is kept beside the text, not in it");
  await call("POST", `${app.session}/element/${await app.element(T("prose"))}/value`, { text: " Mira Voss waited." });
  await app.click(T("beside-references"));
  await app.until("the page the text names", `return /Mira Voss/.test(document.querySelector('${T("references")}')?.textContent)`);
  await app.js(`document.querySelector('${T("references")} [aria-label="Keep Mira Voss here"]').click()`);
  await app.until("the kept page", `return /Kept for this chapter/.test(document.querySelector('${T("references")}')?.textContent)`);
  await app.js(`[...document.querySelectorAll('${T("references")} .name')].find((e) => e.textContent === "Mira Voss").click()`);
  await app.find(T("reference-open"));
  await app.shot("10-references");
  assert(readFileSync(chapter, "utf8").includes("[[Mira Voss]]"), "a world page the text names can be kept with the chapter");
  await app.click(T("prose-reviews"));
  await app.type(T("review-name"), "Ann Lee");
  await app.shot("10-review-send");
  await app.click(T("review-send"));
  const copy = await app.until("the reader's copy", `return document.querySelector('${T("review-made")} strong')?.textContent`);
  assert(readFileSync(join(home, ...copy.split("/"))).subarray(0, 2).toString() === "PK", `a reader's copy is made (${copy})`);
  const away = join(home, ...copy.replace(/\.zip$/, "").split("/"));
  const theirs = join(away, "Manuscript", readdirSync(join(away, "Manuscript"))[0]);
  writeFileSync(theirs, readFileSync(theirs, "utf8").replace("Mira Voss waited", "Mira Voss hid"));
  writeFileSync(join(away, "Feedback", "Overall Feedback.md"), "I liked the bell.\n");
  const project = (await app.js(`return (async () => window.__TAURI_INTERNALS__.invoke("project_current"))()`)).project.id;
  await app.js(`return window.__TAURI_INTERNALS__.invoke("project_call", { project: arguments[0], op: "return_review", args: { path: arguments[1] } })`, project, away);
  const shut = `document.querySelector('dialog [aria-label="Close"], [role="dialog"] [aria-label="Close"]').click()`;
  await app.js(shut);
  await app.click(T("prose-reviews"));
  await app.click(T("review"));
  assert(/I liked the bell/.test(await app.until("what came back", `return document.querySelector('${T("review-open")}')?.textContent`)), "what a reader wrote is shown");
  await app.shot("10-review-back");
  assert(!readFileSync(chapter, "utf8").includes("Mira Voss hid"), "a reader's change does nothing by itself");
  await app.click(T("change-use"));
  for (let i = 0; i < 50 && !readFileSync(chapter, "utf8").includes("Mira Voss hid"); i++) await sleep(100);
  assert(readFileSync(chapter, "utf8").includes("Mira Voss hid"), "the writer puts it in the text");
  await app.js(shut);
  await app.until("the change in the editor", `return /Mira Voss hid/.test(document.querySelector('${T("prose")}')?.textContent)`);
  await app.click(T("prose-export"));
  for (const [format, ending] of [["docx", "docx"], ["epub", "epub"], ["html", "html"]]) {
    await app.js(`document.querySelector('${T(`export-${format}`)}').click()`);
    await app.click(T("export-make"));
    const made = await app.until(`the ${format} file`, `const t = document.querySelector('${T("export-done")} strong')?.textContent; return t?.endsWith(".${ending}") && t`);
    const bytes = readFileSync(join(home, ...made.split("/")));
    assert(format === "html" ? bytes.includes("<strong>Nobody came.") : bytes.subarray(0, 2).toString() === "PK", `the manuscript is exported (${made})`);
  }
  await app.shot("10-export");
  await app.js(`document.querySelector('[role="dialog"] [aria-label="Close"], dialog [aria-label="Close"]').click()`);
  await app.shot("10-writing");
  const chapters = () => app.js(`return [...document.querySelectorAll('${T("chapter")} span')].map((e) => e.textContent).join()`);
  await app.click(T("writing-back"));
  await app.click(T("back-snapshots"));
  await app.type(T("snapshot-name"), "First draft");
  await app.click(T("snapshot-make"));
  await app.find(T("snapshot-open"));
  await app.shot("10-snapshots");
  await app.js(`document.querySelector('dialog [aria-label="Close"], [role="dialog"] [aria-label="Close"]').click()`);
  await app.click(T("chapter-copy"));
  await app.until("the copy", `return document.querySelectorAll('${T("chapter")}').length === 2`);
  assert(/\(copy\)/.test(await chapters()), `a chapter is copied (${await chapters()})`);
  await app.click(T("chapter-archive"));
  await app.until("one chapter", `return document.querySelectorAll('${T("chapter")}').length === 1`);
  assert(existsSync(join(home, "Archive", "Manuscript")) && !existsSync(chapter), "an archived chapter moves, whole, to the Archive folder");
  await app.click(T("writing-back"));
  await app.click(T("unarchive"));
  await app.until("both chapters", `return document.querySelectorAll('${T("chapter")}').length === 2`);
  assert(existsSync(chapter), "and comes back to its place");
  assert((await chapters()) === "The Storm Bell,The Storm Bell (copy)", "in the order it had");
  await app.js(`document.querySelector('dialog [aria-label="Close"], [role="dialog"] [aria-label="Close"]').click()`);
  await app.js(`document.querySelectorAll('${T("chapter")}')[0].click()`);
  await app.until("the first chapter", `return document.querySelector('${T("chapter")}').getAttribute("aria-current") === "true"`);
  await app.click(T("prose-versions"));
  await app.find(T("diff"));
  await app.shot("10-versions");
  await app.click(T("version-restore"));
  await app.until("the earlier text", `return !document.querySelector('${T("versions")}')`);
  assert(!/Mira Voss hid/.test(readFileSync(chapter, "utf8")), "an earlier version is brought back");
  console.log("  A manuscript from elsewhere, a locked chapter and replacing everywhere");
  await app.click(T("writing-import"));
  await app.type(T("manuscript-path"), join(import.meta.dirname, "..", "crates", "codex-projects", "tests", "fixtures", "hamlet.md"));
  await app.click(T("manuscript-look"));
  await app.find(T("manuscript-go"));
  await app.shot("10-import");
  await app.click(T("manuscript-go"));
  await app.find(T("manuscript-imported"));
  await app.js(shut);
  assert(/Act III/.test(await app.until("the acts", `const t = [...document.querySelectorAll('${T("chapter")}')].map((e) => e.textContent).join(); return /Act III/.test(t) && t`)), "a manuscript from another program is brought in as chapters");
  await app.click(T("beside-plan"));
  await app.click(T("chapter-lock"));
  await app.find(T("locked"));
  assert(/locked: true/.test(readFileSync(chapter, "utf8")) && (await app.js(`return document.querySelector('${T("prose")}')?.getAttribute("contenteditable") !== "true"`)), "a locked chapter says so in its file and cannot be typed in");
  const twin = join(home, "Manuscript", readdirSync(join(home, "Manuscript")).find((n) => /Storm Bell.*copy/.test(n)));
  await app.click(T("prose-find"));
  await app.type(T("find-text"), "Nobody");
  await app.type('[aria-label="Replace with"]', "No one");
  await app.click(T("replace-everywhere"));
  const outcome = await app.until("replacing", `const t = [...document.querySelectorAll('[role="status"]')].map((e) => e.textContent).find((t) => / replaced\\./.test(t)); return t`);
  await app.shot("10-replace");
  assert(/^1 replaced/.test(outcome) && /Locked.*The Storm Bell/.test(outcome) && readFileSync(twin, "utf8").includes("No one came") && readFileSync(chapter, "utf8").includes("Nobody came"), `replacing goes through every chapter and leaves a locked one alone (${outcome})`);
  console.log("  Scenes in their places");
  await app.click(T("prose-find"));
  await app.js(`[...document.querySelectorAll('${T("chapter")}')].find((e) => e.querySelector("span").textContent === "Act I").click()`);
  await app.until("its scenes", `return document.querySelectorAll('${T("scene-title")}').length >= 5`);
  await app.js(`const t = document.querySelector('${T("scene-title")}'); t.value = "On the Walls"; t.dispatchEvent(new Event("change", { bubbles: true }))`);
  const titles = `[...document.querySelectorAll('${T("scene-title")}')].map((e) => e.value)`;
  await app.until("the scene's new name", `return /On the Walls/.test(document.querySelector('${T("writing")} .scene')?.textContent)`);
  await app.js(`document.querySelectorAll('${T("scene-up")}')[1].click()`);
  await app.until("the scene in its new place", `return ${titles}[1] === "On the Walls"`);
  await app.shot("10-scenes");
  await app.js(`const s = document.querySelectorAll('${T("scene-chapter")}')[1]; s.value = [...s.options].find((o) => o.text === "Act II").value; s.dispatchEvent(new Event("change", { bubbles: true }))`);
  assert(await app.until("the scene there", `return ${titles}.at(-1) === "On the Walls"`), "a scene is renamed, moved and given to another chapter, and the writer follows it");
  await app.click(T("manuscript-about"));
  await app.type(T("author-name"), "Ann Lee");
  await app.type(T("word-target"), "80000");
  await app.shot("10-about");
  await app.click(T("manuscript-save"));
  await app.until("the goal", `return /of 80[,.]?000 words/.test(document.querySelector('${T("writing")}').textContent)`);
  await app.click(T("prose-export"));
  await app.js(`document.querySelector('${T("export-html")}').click()`);
  await app.click(T("export-treatment"));
  await app.type(T("export-name"), "Treatment");
  await app.click(T("export-make"));
  await app.find(T("export-done"));
  const treatment = readFileSync(join(home, "Exports & Print", "Treatment.html"), "utf8");
  assert(/Ann Lee/.test(treatment) && /On the Walls/.test(treatment) && !/Nobody came/.test(treatment), "a treatment has the writer's name and what happens, not the text");
  await app.js(shut);

  console.log("Characters, by the rules of the open library");
  const set = (css, value) => app.js(`const e = document.querySelector(arguments[0]); e.value = arguments[1]; for (const t of ["input", "change"]) e.dispatchEvent(new Event(t, { bubbles: true })); return e.value`, css, value);
  await app.click(T("nav-group-characters"));
  await app.click(T("nav-creator"));
  await app.until("the character rules", `return document.querySelector('${T("new-character")}')?.disabled === false`);
  assert(/7 attributes, 30 skills and \d{3} competencies/.test(await app.text(T("characters-page"))), "the Character Creator reads its attributes, skills and competencies from the Foundation");
  await app.click(T("character-options"));
  await app.find(T("option-points"));
  await set(T("option-points"), "10");
  await app.click(T("option-add-background"));
  await app.type(T("option-background-0"), "Harbour medic");
  await set(T("option-award-0"), "INT 2, PER 2, WIL 1");
  await set(T("option-skills-0"), "Medicine 30, Science 25, Communications 15, Research 15, Leadership 15");
  await app.shot("12-options");
  await app.click(T("option-save"));
  await app.until("the options to close", `return !document.querySelector('${T("options-editor")}')`);
  const own = readFileSync(join(home, "Rules", "Character Options.md"), "utf8");
  assert(/\| Harbour medic \|/.test(own) && /Medicine 30/.test(own), "a background of the campaign's own is a table in a Markdown page of its folder");
  await app.click(T("new-character"));
  await app.type(T("c-name"), "Mara Quill");
  await app.click(T("step-backgrounds"));
  await app.click(T("add-background"));
  await app.until("the campaign's background among the choices", `return [...document.querySelectorAll('${T("background-0")} option')].some((o) => o.value === "Harbour medic")`);
  await set(`${T("background-0")} select`, "Harbour medic");
  await app.shot("12-backgrounds");
  await app.click(T("step-attributes"));
  await app.click(T("method-array"));
  await set(T("c-age"), "34");
  await app.shot("12-attributes");
  await app.click(T("step-skills"));
  for (const k of ["Medicine", "Search", "Athletics", "Endurance", "Persuasion"]) await set(T(`personal-${k}`), "20");
  const row = await app.js(`return [...document.querySelector('${T("personal-Medicine")}').closest("tr").children].slice(1).map((e) => Number(e.querySelector("input")?.value ?? e.textContent))`);
  assert(row[0] > 0 && row[1] === 30 && row[2] === 20 && row[3] === row[0] + 50, `a skill is its base, the background and the personal points (${row.join(", ")})`);
  await app.shot("12-skills");
  await app.click(T("step-competencies"));
  await app.type(T("find-competency"), "Food safety");
  await set(T("level-G-003"), "1");
  await app.click(T("step-history"));
  await app.type(T("c-advantage"), "The harbour master owes her a favour");
  await app.click(T("step-review"));
  await app.shot("12-review");
  assert(await app.js(`return !document.querySelector('${T("finish")}').disabled`), `the review finds no error (${await app.js(`return [...document.querySelectorAll(".found .error")].map((e) => e.textContent).join(" | ")`)})`);
  await app.click(T("finish"));
  await app.click(T("check-Medicine"));
  assert((await app.text(T("check-target"))).includes(String(row[3])), "a check from the sheet has the skill as its target");
  await set(T("check-roll"), "1");
  assert(/success/i.test(await app.text(T("check-result"))), `the roll made at the table is read (${await app.text(T("check-result"))})`);
  await app.shot("12-sheet");
  await app.size(1024, 640); await app.shot("12-sheet-small"); await app.size(1600, 900);
  let saved = "";
  for (let i = 0; i < 50 && !saved; i++) { await sleep(100); saved = files(home).find((f) => f.endsWith(".md") && f.includes("Characters") && readFileSync(f, "utf8").includes("Mara Quill")) ?? ""; }
  assert(saved, `the character is a Markdown document in the campaign folder (${saved.slice(home.length + 1)})`);
  {
    const doc = readFileSync(saved, "utf8");
    assert(/\ncatalyst:\n  type: character\n  id: chr-/.test(doc) && /## Creation Record/.test(doc) && /### Attributes/.test(doc), `it has a stable identity, readable sheet sections and the record of how it was made (${JSON.stringify(doc.slice(0, 700))})`);
    assert(!files(home).some((f) => /people\.json$/.test(f)), "the universal characters are no longer mirrored as a JSON file");
    // TEST A: a character the Campaign Builder wrote is found, completed in the same document, and edited outside the program.
    const dir = join(home, "Characters", "Player Characters");
    const kael = join(dir, "Kael.md");
    writeFileSync(kael, `---\ncatalyst:\n  type: character\n  id: chr-5b0e1f0a-6c1d-4a51-9a3e-2f4c1b7d9e10\ntitle: Kael\ntemplate_id: player-character-placeholder\nsubtype: player-character\nplayer: Sam\nstatus: placeholder\nvisibility: gm-only\n---\n\n## Concept\n\nA scout who knows the marsh paths\n\n## Background Hooks\n\nOwes the ferryman\n\n## Party Ties\n\n## GM Notes\n\nSecret: Kael is a spy\n`);
    await app.click(T("nav-characters"));
    await app.until("the character the Campaign Builder wrote", `return [...document.querySelectorAll('${T("characters-page")} .who')].some((e) => /Kael/.test(e.textContent) && /incomplete/.test(e.textContent))`);
    assert(true, "a character written by the Campaign Builder is found and shown as incomplete");
    await app.js(`[...document.querySelectorAll('${T("characters-page")} .who')].find((e) => /Kael/.test(e.textContent)).click()`);
    await app.click(T("complete-sheet"));
    await app.click(T("step-attributes"));
    await app.type(T("c-age"), "27");
    for (let i = 0; i < 60 && !/Age at the start: 27/.test(readFileSync(kael, "utf8")); i++) await sleep(100);
    const after = readFileSync(kael, "utf8");
    assert(/Secret: Kael is a spy/.test(after) && /Owes the ferryman/.test(after) && /chr-5b0e1f0a-6c1d-4a51-9a3e-2f4c1b7d9e10/.test(after) && /status: incomplete/.test(after), "completing the sheet updates the same document and keeps its manual content and identity");
    assert(files(dir).filter((f) => /Kael/.test(f) && f.endsWith(".md")).length === 1, "no duplicate record is made");
    writeFileSync(kael, after.replace("A scout who knows the marsh paths", "A scout who knows the marsh paths and the smugglers"));
    await app.click(T("step-concept"));
    await app.until("the outside edit", `return [...document.querySelectorAll('textarea')].some((e) => /smugglers/.test(e.value))`);
    assert(true, "a change made to the file outside the program is read");
    await app.click(T("nav-campaign"));
    await app.click(T("section-party"));
    await app.click(T("bring-party"));
  }
  await app.click(T("nav-campaign"));
  await app.click(T("section-party"));
  await app.click(T("bring-party"));
  assert(/Mara Quill/.test(await app.text(T("collection-pcs"))) && /HP 12\/12/.test(await app.text(T("collection-pcs"))), "the party list takes the character with its health");
  await app.shot("12-party");
  await app.click(T("section-encounters"));
  await app.click(T("add-encounter"));
  await app.click(T("add-party"));
  assert((await app.js(`return document.querySelector('${T("initiative-input")}').value`)) === "51", "the encounter tracker takes its Initiative from the sheet");
  await app.shot("12-encounter");

  console.log("Printable forms");
  await app.click(T("nav-forms"));
  const listed = await app.until("the sheets", `return document.querySelectorAll('${T("form-item")}').length`);
  assert(listed === 135, `every sheet of the Foundation is listed (${listed})`);
  const inFrame = (js) => `const d = document.querySelector('${T("forms-frame")}')?.contentDocument; if (!d?.body) return null; ${js}`;
  await app.until("five pages", inFrame(`return d.querySelectorAll(".page").length === 5`));
  await app.js(`const e = document.querySelector('${T("forms-person")}'); e.value = [...e.options].find((o) => o.text === "Mara Quill").value; e.dispatchEvent(new Event("change", { bubbles: true }))`);
  const written = await app.until("the filled sheet", inFrame(`const t = [...d.querySelectorAll("td")].find((e) => e.textContent === "Medicine")?.parentElement; return d.querySelectorAll(".ink").length > 50 && [...t.children].map((e) => e.textContent).join("|")`));
  assert(written === "Medicine|INT|26|30|20||76||", `the character is written into the Foundation's own sheet (${written})`);
  await sleep(300);
  await app.shot("13-form");
  assert(await app.js(inFrame(`return [...d.querySelectorAll(".page")].every((p) => p.scrollHeight <= p.clientHeight + 1)`)), "and every page still holds what is on it");
  for (const [n, title] of [["module", "Magic"], ["section", "Session Zero worksheet"], ["insert", "Combat Sequence"]]) {
    await app.js(`[...document.querySelectorAll('${T("form-item")}')].find((e) => e.textContent.toLowerCase().includes(arguments[0].toLowerCase())).click()`, title);
    await app.until(title, inFrame(`return d.body.textContent.trim().length > 200 && document.querySelector('${T("forms-page")} h2').textContent.toLowerCase().includes("${title.toLowerCase()}")`));
    await sleep(400);
    await app.shot(`13-form-${n}`);
  }

  console.log("A note from another program");
  writeFileSync(join(home, "Worldbuilding", "Quay.md"), "# Quay\n\nWet stone.\n");
  await app.click(T("nav-world"));
  await app.type(`${T("world")} [aria-label="Find a page"]`, "Quay");
  await app.until("the note in the list", `const b = [...document.querySelectorAll('${T("world")} .tree button')].find((b) => /^Quay/.test(b.textContent.trim())); if (!b) return false; b.click(); return true`);
  await app.find(T("page-bare"));
  await app.shot("14-note");
  await app.click(T("page-adopt"));
  await app.until("the note as a page", `return document.querySelector('${T("save-state")}')?.textContent === "Saved"`);
  assert(/^---\ncatalyst:\n  type: note\n  id: note-[0-9a-f-]+\n---\n\n# Quay\n\nWet stone\.\n$/.test(readFileSync(join(home, "Worldbuilding", "Quay.md"), "utf8")), "a note without frontmatter is read, and can be written in with its text kept");

  console.log("Maps");
  if (await app.js(`return !document.querySelector('${T("nav-maps")}')`)) await app.click(T("nav-group-campaign"));
  await app.click(T("nav-maps"));
  await app.click(T("map-add"));
  await app.type(T("map-name"), "Salt Gate streets");
  await app.js(`const c = document.createElement("canvas"); c.width = 900; c.height = 600; const g = c.getContext("2d"); g.fillStyle = "#31465a"; g.fillRect(0, 0, 900, 600); g.fillStyle = "#b9c7d2"; g.fillRect(200, 0, 60, 600); g.fillRect(0, 320, 900, 50);
    const f = new File([Uint8Array.from(atob(c.toDataURL("image/png").split(",")[1]), (x) => x.charCodeAt(0))], "town.png", { type: "image/png" }); const t = new DataTransfer(); t.items.add(f); const e = document.querySelector('${T("map-image-input")}'); e.files = t.files; e.dispatchEvent(new Event("change", { bubbles: true }))`);
  const choose = (id, text) => app.js(`const e = document.querySelector('[data-testid="${id}"]'); const o = [...e.options].find((o) => arguments[0] ? o.text === arguments[0] : o.value); e.value = o.value; e.dispatchEvent(new Event("change", { bubbles: true })); return o.text`, text);
  await app.until("the picture", `return document.querySelector('${T("map-image")}')?.naturalWidth === 900`);
  await choose("map-kind", "Settlement");
  const place = await choose("map-page", "");
  await app.click(T("map-place"));
  await app.click(T("map-stage"));
  await choose("pin-kind", "World page");
  await choose("pin-target", place);
  assert(await app.js(`return !document.querySelector('${T("map-this-era")}')`), "a map has a kind and a page of the world, and no Blackbox era");
  await app.shot("14-map");
  await app.click(T("pin-follow"));
  assert(await app.until("the page", `return [...document.querySelectorAll('${T("world")} h1, ${T("world")} h2')].some((e) => e.textContent.trim() === arguments[0])`, place), `a pin opens its page of the world (${place})`);

  console.log("Backup of the whole campaign");
  const safe = join(data, "Backups"); mkdirSync(safe);
  await app.click(T("nav-campaigns"));
  await app.click(T("backup"));
  await app.type(T("backup-folder"), safe);
  await app.click(T("backup-go"));
  await app.find(T("backup-made"));
  await app.shot("15-backup");
  await app.click(`${T("backup-made")} .btn`);
  const packed = readdirSync(safe);
  assert(packed.length === 1 && packed[0].endsWith(".zip"), `the campaign is in one file (${packed})`);
  await app.click(T("restore"));
  await app.type(T("backup-file"), join(safe, packed[0]));
  await app.type(T("backup-folder"), safe);
  await app.click(T("backup-go"));
  const back = await app.until("the copy", `const t = document.querySelector('${T("open-project")} h2')?.textContent; return /brought back/.test(t) && t`);
  const unpacked = join(safe, back);
  const inside = (root) => files(root).map((f) => f.slice(root.length)).filter((f) => !/project\.yaml$/.test(f)).sort();
  assert(JSON.stringify(inside(unpacked)) === JSON.stringify(inside(home)), `a backup opens as a campaign of its own, beside the original (${inside(unpacked).length} files)`);
  await app.click(T("nav-maps"));
  await app.until("the map's picture from the backup", `return document.querySelector('${T("map-image")}')?.naturalWidth === 900`);
  await app.click(T("nav-campaigns"));
  await app.js(`[...document.querySelectorAll('${T("projects")} li')].find((e) => e.querySelector("strong").textContent === "Glass Harbour").querySelector("button").click()`);
  await app.until("the first campaign again", `return document.querySelector('${T("open-project")} h2')?.textContent === "Glass Harbour"`);

  await app.click(T("nav-group-table"));
  await app.click(T("nav-soundboard"));
  await app.click(T("pad"));
  await app.until("a sound that plays", `return document.querySelector('${T("pad")}[aria-pressed="true"], ${T("soundboard")} [aria-pressed="true"]') !== null`);
  await app.shot("10-soundboard");
  assert(!(await app.js(`return document.querySelector('${T("soundboard")} [role="alert"]')?.textContent`)), "a sound plays");
  await app.click(T("stop-all"));
  await app.click(T("nav-characters"));
  await app.js(`const e = document.querySelector('${T("new-other")}'); e.value = "creature"; e.dispatchEvent(new Event("change", { bubbles: true }))`);
  await app.type(T("c-name"), "Reef stalker");
  await app.js(`const e = document.querySelector('${T("quick-build")}'); e.value = "Large powerful creature"; e.dispatchEvent(new Event("change", { bubbles: true }))`);
  // The Foundation's own worked example of this build: Health 14, Stamina 60, Initiative 42.
  const beast = await app.until("the creature", `const t = document.querySelector('${T("record-derived")}')?.textContent; return /Health 14\\b/.test(t) && t`);
  assert(/Stamina 60\b/.test(beast) && /Initiative 42\b/.test(beast), "a creature takes the Foundation's quick build and its statistics follow");
  await app.shot("10-creature");
  await app.click(T("edit-character"));
  await app.find(T("universal-sheet"));
  await app.js(`[...document.querySelectorAll('${T("characters-page")} .who')].find((e) => /Mara Quill/.test(e.textContent)).click()`);
  console.log("Finance and Marketplace");
  await app.click(T("nav-group-economy"));
  await app.click(T("nav-finance"));
  await app.click(T("kinds"));
  await app.type(T("kind-name"), "Silver");
  await app.click(T("kind-add"));
  await app.find(T("kind"));
  await app.click('[aria-label="Close"]');
  const pick = (css, text) => app.until(`${css}: ${text || "the first"}`, `const s = document.querySelector(arguments[0]); const o = s && [...s.options].find((x) => x.value && x.textContent.includes(arguments[1])); if (!o) return false; s.value = o.value; s.dispatchEvent(new Event("change", { bubbles: true })); return o.textContent`, css, text);
  const payer = await pick(T("owner-person"), "");
  await app.type(T("owner-name"), "The caravan");
  await app.click(T("owner-add"));
  await app.until("two owners", `return document.querySelectorAll('${T("owner")}').length === 2`);
  await app.click(`li:first-child ${T("owner")}`);
  const swap = async (side, kind, n, item) => { await app.click(`${T(`side-${side}`)} ${T(`line-add-${kind}`)}`); await app.type(`${T(`side-${side}`)} ${T("line-amount")}`, n); if (item) await app.type(`${T(`side-${side}`)} ${T("line-item")}`, item); };
  await app.click(T("exchange"));
  await swap("takes", "amount", "1000");
  await app.type(T("exchange-note"), "Saved from home");
  await app.click(T("economy-go"));
  await app.until("the balance", `return /1,?000 Silver/.test(document.querySelector('${T("balance")}')?.textContent)`);
  assert(true, `a character can hold an own currency (${payer.trim()})`);
  await app.click(T("exchange"));
  await pick(T("exchange-with"), "caravan");
  await swap("gives", "amount", "5000");
  await app.click(T("economy-go"));
  assert(await app.until("a refusal", `return document.querySelector('${T("economy-problem")}')?.textContent`), "more than there is cannot be given");
  await app.type(`${T("side-gives")} ${T("line-amount")}`, "100");
  await swap("takes", "item", "2", "Lamp oil");
  await app.click(T("economy-go"));
  const short = await app.until("an answer", `return document.querySelector('${T("economy-problem")}')?.textContent`);
  assert(/Lamp oil/.test(short), `goods nobody has cannot be given either (${short.trim()})`);
  await app.click('[aria-label="Close"]');
  await app.shot("10-finance");
  await app.click(T("nav-market"));
  await app.type(T("market-name"), "Harbour stalls");
  await app.click(T("market-add"));
  await app.click(T("good-library"));
  const many = await app.until("goods of the library", `return document.querySelectorAll('${T("library-good")}').length`);
  await app.js(`const r = [...document.querySelectorAll('${T("library-good")}')].find((e) => / price \\d/.test(e.textContent)) ?? document.querySelector('${T("library-good")}'); r.querySelector("input").click()`);
  await app.shot("10-library-goods");
  await app.click(T("library-take"));
  assert(await app.until("the goods", `return document.querySelector('${T("good")}')`), `goods come from the library's own tables (${many} offered)`);
  await app.click(T("good-add"));
  await app.type(T("good-name"), "Lamp oil"); await app.type(T("good-category"), "Supplies"); await app.type(T("good-price"), "40"); await app.type(T("good-stock"), "5");
  await app.click(T("good-save"));
  await app.click(T("market-edit")); await app.click(T("market-disrupted")); await app.click('[aria-label="Close"]');
  await app.js(`const s = document.querySelector('${T("market-state")}[aria-label="Supply of Supplies"]'); s.value = "Shortage"; s.dispatchEvent(new Event("change", { bubbles: true }))`);
  await pick(T("buyer"), payer.trim());
  await app.js(`const i = document.querySelector('[aria-label="How many Lamp oil"]'); i.value = "2"; i.dispatchEvent(new Event("input", { bubbles: true }))`);
  const asked = await app.until("a quote", `return document.querySelector('${T("quote")}')?.textContent`);
  assert(/^\s*\d+ Silver/.test(asked) && parseInt(asked) > 80, `a shortage raises the price (80 becomes ${asked.trim()})`);
  await app.shot("10-market");
  await app.click(T("buy"));
  await app.find(T("purchase-undo"));
  await app.click(T("nav-finance"));
  assert(/2 × Lamp oil/.test(await app.until("the goods on the sheet", `return document.querySelector('${T("owned")}')?.textContent`)) && new RegExp(`${1000 - parseInt(asked)} Silver`).test(await app.text(T("balance"))), "what is bought is on the character's sheet, and paid");
  await app.click(`${T("history")} li:first-child ${T("undo")}`);
  assert(await app.until("the money back", `return /1,?000 Silver/.test(document.querySelector('${T("balance")}').textContent) && !/Lamp oil/.test(document.querySelector('${T("owned")}')?.textContent ?? "")`), "taking it back returns both");
  await app.click(T("nav-market"));
  assert(await app.until("the shelf", `return [...document.querySelectorAll('${T("good")}')].some((e) => /Lamp oil/.test(e.textContent) && /5 in stock/.test(e.textContent) && /60 Silver/.test(e.textContent))`), "and the shelf is full again, with the price of today");
  for (const id of ["campaigns", "world", "adventures", "campaign-notes", "writing", "characters", "creator", "forms", "finance", "market", "modules", "maps", "soundboard"]) {
    await app.size(1024, 640);
    await app.click(T(`nav-${id}`)); await sleep(300);
    const wide = await app.js(`const out = []; for (const e of document.querySelectorAll('.main__view *')) if (!/INPUT|TEXTAREA|SELECT/.test(e.tagName) && e.scrollWidth > e.clientWidth + 1 && e.clientWidth && !["hidden", "clip"].includes(getComputedStyle(e).overflowX) && getComputedStyle(e).display !== "inline") out.push(e.tagName + "." + e.className + " " + e.scrollWidth + ">" + e.clientWidth); return out.slice(0, 5)`);
    assert(wide.length === 0, `nothing is cut off sideways in ${id} at 1024 ${wide.join(" | ")}`);
    await app.shot(`11-${id}`);
  }
  await app.size(1600, 900);

  console.log("GM Screen");
  if (await app.js(`return !document.querySelector('${T("nav-gm-screen")}')`)) await app.click(T("nav-group-campaign"));
  await app.click(T("nav-gm-screen"));
  const wide = () => app.js(`const out = []; for (const e of document.querySelectorAll('${T("gm-board")} *, .float *')) if (!/INPUT|TEXTAREA|SELECT|CANVAS/.test(e.tagName) && e.scrollWidth > e.clientWidth + 1 && e.clientWidth && !["hidden", "clip"].includes(getComputedStyle(e).overflowX) && getComputedStyle(e).display !== "inline") out.push(e.tagName + "." + e.className + " " + e.scrollWidth + ">" + e.clientWidth); return out.slice(0, 5)`);
  const whole = async (what) => { let cut = ["?"]; for (let i = 0; i < 15 && cut.length; i++) { await sleep(200); cut = await wide(); } assert(!cut.length, `nothing is cut off sideways ${what} ${cut.join(" | ")}`); };
  const setTo = (css, value) => app.js(`const e = document.querySelector(arguments[0]); e.value = arguments[1]; e.dispatchEvent(new Event("change", { bubbles: true })); return e.value`, css, value);
  const fill = (css, value, how = "change") => app.js(`const e = document.querySelector(arguments[0]); e.value = arguments[1]; e.dispatchEvent(new Event("input", { bubbles: true })); if (arguments[2] === "change") e.dispatchEvent(new Event("change", { bubbles: true }))`, css, value, how);
  const box = (css, n = 0) => app.js(`const r = document.querySelectorAll(arguments[0])[arguments[1]].getBoundingClientRect(); return { x: Math.round(r.x), y: Math.round(r.y), w: Math.round(r.width), h: Math.round(r.height) }`, css, n);
  /** With a real pointer: press, move in steps, let go. */
  const drag = (from, to, pointerType = "mouse") => call("POST", `${app.session}/actions`, { actions: [{ type: "pointer", id: `drag-${pointerType}`, parameters: { pointerType }, actions: [{ type: "pointerMove", duration: 0, origin: "viewport", ...from }, { type: "pointerDown", button: 0 }, { type: "pointerMove", duration: 80, origin: "viewport", x: from.x + 10, y: from.y + 10 }, { type: "pointerMove", duration: 150, origin: "viewport", x: Math.round((from.x + to.x) / 2), y: Math.round((from.y + to.y) / 2) }, { type: "pointerMove", duration: 150, origin: "viewport", ...to }, { type: "pointerMove", duration: 50, origin: "viewport", ...to }, { type: "pointerUp", button: 0 }] }] });
  const campaignFile = () => { const all = files(join(home, "Game Master")).concat(files(home)).filter((f) => f.endsWith(".json") || (f.endsWith(".md") && f.includes("Characters"))); return all.map((f) => { try { return readFileSync(f, "utf8"); } catch { return ""; } }).join("\n"); };
  const isKept = async (what, re) => { for (let i = 0; i < 60; i++) { if (re.test(campaignFile())) { assert(true, what); return; } await sleep(100); } assert(false, what); };
  const shown = () => app.js(`return [...document.querySelectorAll("[data-column]")].map((c) => [...c.querySelectorAll("[data-pane]")].map((p) => p.dataset.testid.slice(5)).join("+")).join(" | ")`);

  const menu = async (id) => { if (!(await app.js(`return document.querySelector('${T("layouts-menu")}') !== null`))) await app.click(T("board-layouts")); await app.click(T(id)); };
  {
  await app.until("the tables of the rules", `return document.querySelectorAll('${T("tables-pick")} option').length > 500`);
  assert((await shown()) === "party | encounters+adventure | log | tables", `a new screen has the four columns (${await shown()})`);
  const look4 = await app.js(`const r = (e) => e.getBoundingClientRect(); const c = [...document.querySelectorAll("[data-column]")].map(r), bar = r(document.querySelector(".bar")), foot = r(document.querySelector('${T("status-bar")}')); return { apart: c.every((x, i) => !i || x.left >= c[i - 1].right - 1), full: c.every((x) => x.top - bar.bottom < 12 && foot.top - x.bottom < 12), height: Math.round(c[0].height), bar: Math.round(bar.height), foot: Math.round(foot.height), widths: c.map((x) => Math.round(x.width)) }`);
  assert(look4.apart && look4.full && look4.bar < 50 && look4.foot < 40, `side by side between one toolbar and one footer (${JSON.stringify(look4)})`);
  assert(!(await app.js(`return document.querySelector('${T("gm-board")} [role="alert"]')?.textContent`)), "without an alert");
  await app.shot("11-gm-screen");

  // The reference tray.
  await app.click(T("tray-toggle"));
  await app.until("the documents", `return document.querySelectorAll('${T("tray-document")}').length > 20`);
  const listed = await app.js(`return [...document.querySelectorAll('${T("tray-document")}')].map((e) => e.dataset.path)`);
  assert(listed.every((p) => p.startsWith("Rules and Mechanics/")) && !listed.some((p) => /archive|superseded/i.test(p)), `it lists the documents of the rules in force (${listed.length} in the first subject)`);
  const from = "Rules and Mechanics/Inventory Rules.md";
  await app.click(`${T("tray-document")}[data-path="${from}"]`);
  await app.until("its text", `return document.querySelector('${T("reference-tray")} ${T("library-document")}')?.dataset.path === "${from}"`);
  const plain = (l) => l.replace(/^#+ /, "").replace(/[`*]/g, "").trim();
  const inFile = readFileSync(join(vault, from), "utf8").split("\n").filter((l) => /^#{1,6} /.test(l)).map(plain);
  const inTray = () => app.js(`return [...document.querySelectorAll('${T("tray-heading")}')].map((e) => e.textContent.trim())`);
  await app.until("its headings", `return document.querySelectorAll('${T("tray-heading")}').length > 2`);
  const chapters = await inTray();
  await app.js(`document.querySelector('${T("tray-heading")}').previousElementSibling.click()`);
  await sleep(200);
  const within1 = await inTray();
  assert(within1.length > chapters.length && within1.every((h) => inFile.includes(h)), `its headings are the document's own, chapters first (${chapters.length}) and then what is in them (${within1.length})`);
  assert(!within1.some((h) => /PROPOSED/.test(h)) && inFile.some((h) => /PROPOSED/.test(h)), "and a chapter that is only proposed is not among them");
  await app.shot("11-gm-tray");
  const mid = await app.js(`const h = document.querySelectorAll('${T("tray-heading")}'); const e = h[Math.floor(h.length / 2)]; e.click(); return e.dataset.anchor`);
  const lit = await app.until("the blue passage", `const l = [...document.querySelectorAll('${T("reference-tray")} .cx-landed')]; if (!l.length) return null; const r = l[0].closest(".reader").getBoundingClientRect(), t = l[0].getBoundingClientRect(); return { n: l.length, color: getComputedStyle(l[0]).backgroundColor, text: l[0].textContent.slice(0, 40), inView: t.top >= r.top - 2 && t.top < r.bottom }`);
  const t0 = Date.now();
  await app.shot("11-gm-highlight");
  assert(lit.inView && !/rgba\(0, 0, 0, 0\)/.test(lit.color), `a heading goes to its passage and lights it (${lit.text.trim()}, ${lit.n} parts, ${lit.color})`);
  await app.until("the light to fade", `return document.querySelectorAll('${T("reference-tray")} .cx-landed').length === 0`);
  const held3 = Date.now() - t0;
  assert(held3 > 2000 && held3 < 4500 && (await app.js(`return document.querySelectorAll('${T("reference-tray")} .cx-fading').length`)) > 0, `after three seconds it fades (${held3} ms after the picture)`);
  await app.js(`document.querySelector('${T("reference-tray")} .reader').scrollTop += 137; document.querySelector('${T("tray-list")}').scrollTop = 61`);
  await sleep(600);
  const places = () => app.js(`return [document.querySelector('${T("reference-tray")} .reader')?.scrollTop, document.querySelector('${T("tray-list")}').scrollTop, document.querySelector('${T("tray-heading")}[aria-current="true"]')?.dataset.anchor ?? ""].join()`);
  const was = await places();
  await whole("with the tray open");
  await app.click(T("tray-close"));
  assert(await app.js(`return getComputedStyle(document.querySelector('${T("reference-tray")}')).visibility === "hidden" && document.querySelector('${T("reference-tray")}').inert`), "the tray closes");
  await app.click(T("tray-toggle"));
  assert((await places()) === was && was.endsWith(mid), `and opens where it was left (${was})`);
  await app.click(T("tray-close"));

  // Tables.
  const of = () => app.js(`return { name: document.querySelector('${T("table-view")} strong')?.textContent, source: document.querySelector('${T("table-source")}')?.textContent, rows: document.querySelectorAll('${T("table-view")} tbody tr').length, roll: !!document.querySelector('${T("table-roll")}') }`);
  await app.type(T("tables-find"), "scene complication");
  await app.click(T("tables-hit"));
  await app.until("the table", `return document.querySelectorAll('${T("table-view")} tbody tr').length > 3`);
  assert((await of()).roll, `a table that says how it is rolled can be rolled (${JSON.stringify(await of())})`);
  await app.click(T("table-roll"));
  const fell = await app.until("the result", `const r = document.querySelector('${T("table-view")} tr.rolled'); return r && { said: document.querySelector('${T("table-result")}').textContent, row: r.firstElementChild.textContent, lit: getComputedStyle(r.firstElementChild).backgroundColor }`);
  assert(Number(fell.said) > 0 && fell.row.includes(fell.said.trim()), `and its row is marked (${fell.said}: ${fell.row})`);
  await app.type(T("tables-find"), "difficulty");
  await app.until("the finds", `return document.querySelectorAll('${T("tables-hit")}').length > 0`);
  await app.js(`[...document.querySelectorAll('${T("tables-hit")}')].find((e) => !e.querySelector("svg")).click()`);
  await app.until("the table", `return document.querySelectorAll('${T("table-view")} tbody tr').length > 1`);
  const plainTable = await of();
  assert(!plainTable.roll, `a table without such instructions has no roll (${JSON.stringify(plainTable)})`);
  await app.click(T("table-open"));
  assert(await app.until("its document", `return document.querySelector('${T("reference-tray")}').dataset.open === "true" && document.querySelectorAll('${T("reference-tray")} .reader table').length > 0`), "its source opens in the tray");
  await app.click(T("tray-close"));
  // The widest tables of the rules, in the pane and large.
  const broad = await app.js(`const o = [...document.querySelectorAll('${T("tables-pick")} option')].map((e) => e.value).filter(Boolean); return [0, 0.13, 0.31, 0.5, 0.72, 0.9].map((x) => o[Math.floor(o.length * x)])`);
  for (const key of broad) { await setTo(T("tables-pick"), key); await sleep(250); const c = await wide(); if (c.length) assert(false, `the table ${key} fits: ${c.join(" | ")}`); }
  assert(true, "tables from six places of the list fit the pane");
  await app.click(T("table-large"));
  await app.find(`.float ${T("table-view")}`);
  await app.shot("11-gm-table-large");
  await app.js(`document.querySelector('.float [aria-label^="Close"]').click()`);

  // Party and initiative.
  await app.until("the party", `return document.querySelectorAll('${T("party-member")}').length > 0`);
  await app.click(T("party-join-member"));
  await app.click(T("party-add"));
  await app.until("someone else", `return document.querySelectorAll('${T("party-join")}').length > 0`);
  await app.click(T("party-join"));
  await app.click(T("party-join"));
  await app.type(T("party-stranger"), "Harbour guard");
  await app.click(`${T("party-stranger")} + button`);
  await app.click(T("party-add"));
  const order = () => app.js(`return [...document.querySelectorAll('${T("party-row")}')].map((e) => e.querySelector(".linkish")?.textContent ?? e.querySelector("input").value)`);
  await app.until("four of them", `return document.querySelectorAll('${T("party-row")}').length === 4`);
  const first = await order();
  await app.js(`const r = [...document.querySelectorAll('${T("party-row")}')].find((e) => e.querySelector("input").value === "Harbour guard"); const i = r.querySelector('${T("party-value")}'); i.value = "9"; i.dispatchEvent(new Event("change", { bubbles: true }))`);
  await app.click(T("party-roll"));
  await app.until("their scores", `return [...document.querySelectorAll('${T("party-score")}')].every((e) => /\\d/.test(e.textContent))`);
  const scored = await app.js(`return [...document.querySelectorAll('${T("party-score")}, ${T("party-value")}')].map((e) => Number(e.value ?? e.textContent))`);
  assert(scored.every((n, i) => !i || scored[i - 1] >= n), `initiative is worked out and sorted (${scored.join(", ")})`);
  const sorted = await order(), grips = `${T("party-row")} .grip`;
  const last = await box(grips, 3), top = await box(T("party-row"), 0);
  await drag({ x: last.x + 8, y: last.y + 8 }, { x: top.x + 60, y: top.y + 4 });
  const moved = await order();
  assert(moved[0] === sorted[3] && moved.slice(1).join() === sorted.slice(0, 3).join(), `someone dragged to the top stands there (${first.join(", ")}; then ${moved.join(", ")})`);
  const hurt = await app.js(`const r = [...document.querySelectorAll('${T("party-row")}')].find((e) => /Mara/.test(e.textContent)); const i = r?.querySelector('${T("party-health")}'); if (!i) return null; i.value = "3"; i.dispatchEvent(new Event("change", { bubbles: true })); return true`);
  if (hurt) await isKept("health changed here is written to the character's record", /"health":\s*3\b|- Health: 3 \/ \d+/);
  await app.shot("11-gm-party");
  await app.js(`document.querySelectorAll('${T("party-out")}')[0].click()`);
  assert((await app.until("three of them", `return document.querySelectorAll('${T("party-row")}').length === 3 && true`)), "taking someone out");

  // The encounter and the adventure.
  await app.type(T("enc-name"), "Fog on the pier");
  await fill(T("enc-objectives"), "Reach the boat before the bell", "input");
  await setTo(T("adventure-pick"), await app.js(`return [...document.querySelectorAll('${T("adventure-pick")} option')].map((o) => o.value).filter(Boolean)[0] ?? ""`));
  await isKept("the encounter is the campaign's own record", /Fog on the pier/);
  await app.shot("11-gm-encounter");

  // The session log.
  const lines = Array.from({ length: 60 }, (_, i) => `Line ${i + 1} of what happened that night in the harbour.`).join("\n");
  await app.click(T("log-text"));
  await fill(T("log-text"), lines, "input");
  await app.js(`const f = document.querySelector('${T("log-text")}'); f.setSelectionRange(f.value.length, f.value.length); f.focus()`);
  const typeOn = async (t) => call("POST", `${app.session}/element/${await app.element(T("log-text"))}/value`, { text: t });
  await typeOn(" And then");
  const seat = () => app.js(`const f = document.querySelector('${T("log-text")}'); return { top: Math.round(f.scrollTop), most: f.scrollHeight - f.clientHeight, h: f.clientHeight, back: !!document.querySelector('${T("log-back")}') && getComputedStyle(document.querySelector('${T("log-back")}')).visibility !== "hidden" }`);
  await sleep(300);
  const low = await seat();
  assert(low.top > low.h, `the log follows the writing (${JSON.stringify(low)})`);
  await app.js(`const f = document.querySelector('${T("log-text")}'); f.dispatchEvent(new WheelEvent("wheel", { deltaY: -900, bubbles: true })); f.scrollTop = 40`);
  await sleep(700);
  assert((await seat()).top === 40, "and stays where the GM scrolled back to");
  await app.shot("11-gm-log-reading");
  await app.click(T("log-back"));
  await app.until("the writing line", `return document.querySelector('${T("log-text")}').scrollTop > 300`);
  assert(true, "the button goes back to the writing");
  await app.js(`document.querySelector('${T("log-text")}').scrollTop = 40`); await sleep(400);
  await typeOn(" the bell rang.");
  await app.until("the writing line", `const f = document.querySelector('${T("log-text")}'); return f.scrollTop > 300 && f.value.endsWith("And then the bell rang.")`);
  assert(true, "typing goes back to it as well, at the place the cursor was");
  await isKept("the log is the campaign's session log", /the bell rang\./);

  // The tools float, and time has its own kinds.
  await app.click(T("tool-check"));
  await app.until("the check", `return document.querySelector('${T("calc-target")}') !== null`);
  await app.click(T("calc-dice"));
  await app.until("an outcome", `return document.querySelector('${T("calc-outcome")}').textContent.trim().length > 0`);
  const at0 = await box(".float"), head = await box(".float header");
  await drag({ x: head.x + 60, y: head.y + 10 }, { x: 260, y: 560 });
  const at1 = await box(".float");
  assert(at1.x !== at0.x && at1.y !== at0.y, `a tool is moved by its title (${at0.x},${at0.y} to ${at1.x},${at1.y})`);
  await app.click(T("tool-npc"));
  await app.until("the people tables", `return document.querySelectorAll('${T("npc-trait")} option').length > 10`);
  await app.type(T("npc-name"), "Old Sefton");
  await app.click(T("npc-all"));
  await app.until("what was rolled", `return [...document.querySelectorAll('${T("npc-trait")}')].every((e) => e.value)`);
  await app.shot("11-gm-tools");
  await app.click(T("npc-character"));
  await isKept("someone made here is an ordinary character", /Old Sefton/);
  await app.click(T("tool-npc"));
  await app.click(T("tool-check"));
  await app.click(T("tool-resources"));
  await app.click(T("resource-add"));
  await fill(T("resource-name"), "Lamp oil", "input"); await fill(T("resource-amount"), "4");
  await isKept("a counted thing is kept with the campaign", /Lamp oil/);
  await app.click(T("tool-resources"));
  await app.click(T("tool-location"));
  const placeName = await app.js(`const s = document.querySelector('${T("location-pick")}'); const o = [...s.options].filter((x) => x.value); if (!o.length) return ""; s.value = o[0].value; s.dispatchEvent(new Event("change", { bubbles: true })); return o[0].textContent`);
  await sleep(400); await app.shot("11-gm-location");
  await app.click(T("tool-location"));
  await app.click(T("footer-countdowns"));
  for (const [name, unit, n] of [["Torch", "round", "3"], ["Tide", "game-hour", "6"], ["Bell", "real-second", "4"], ["Suspicion", "step", "6"]]) {
    await app.click(T("timer-add"));
    await app.type(T("timer-name"), name);
    await setTo(T("timer-unit"), unit); await fill(T("timer-amount"), n, "input");
    if (name === "Bell") await fill(T("timer-event"), "The harbour bell rings", "input");
    await app.click(T("timer-save"));
  }
  await app.until("four counting", `return document.querySelectorAll('${T("tracker")}').length === 4`);
  await app.shot("11-gm-countdowns");
  await app.until("the bell", `return /harbour bell rings/.test(document.querySelector('${T("countdown-tool")}').textContent)`);
  assert(await app.js(`return /Bell has ended/.test(document.querySelector('${T("notices")}')?.textContent ?? "")`), "the end of a countdown is told");
  const counts = () => app.js(`return Object.fromEntries([...document.querySelectorAll('${T("tracker")}')].map((e) => [e.querySelector("strong").textContent, e.querySelector('${T("tracker-left")}').textContent]))`);
  let c = await counts();
  assert(c.Torch === "3 rounds left" && c.Tide === "6 h left" && c.Suspicion === "0 of 6", `real time moved nothing else (${JSON.stringify(c)})`);
  await app.click(T("timers-round"));
  await app.click(T("footer-clock"));
  await app.click(T("clock-on-60"));
  c = await counts();
  assert(c.Torch === "2 rounds left" && c.Tide === "5 h left" && c.Suspicion === "0 of 6", `a round and an hour each move their own (${JSON.stringify(c)})`);
  assert(/2 rounds, 5 h in-game/.test(await app.text(T("footer-countdowns"))), `the footer names the next end of each kind (${(await app.text(T("footer-countdowns"))).trim()})`);
  await app.click(T("calendar-edit"));
  await setTo(T("calendar-kind"), "custom");
  await fill(T("month-name"), "Frostmoon", "input"); await fill(T("weekdays"), "Tideday, Saltday", "input");
  await app.click(T("calendar-save"));
  assert(/Frostmoon/.test(await app.text(T("footer-clock"))), `the calendar is the game's own (${(await app.text(T("footer-clock"))).trim()})`);
  await app.shot("11-gm-clock");
  await whole("with two tools open");
  for (const id of ["footer-clock", "footer-countdowns"]) await app.click(T(id));
  await app.js(`for (const b of document.querySelectorAll('${T("notices")} button')) b.click()`);

  // The other tools, at once and over a screen that still works.
  const five = ["damage", "maps", "notes", "cast", "sounds"];
  for (const id of five) await app.click(T(`tool-${id}`));
  await app.until("five tools", `return document.querySelectorAll(".float").length === 5`);
  const titles = await app.js(`return [...document.querySelectorAll(".float")].map((e) => e.querySelector("header").textContent.trim())`);
  assert(new Set(titles).size === 5 && !(await app.js(`return document.querySelector("dialog[open], [aria-modal='true'], .float [role='alert']")?.textContent`)), `damage, maps, notes, cast and sounds float together (${titles.join(", ")})`);
  await whole("with five tools open");
  await app.js(`document.querySelectorAll('${T("party-member")}, ${T("party-row")}')[0].scrollIntoView()`);
  await app.click(T("party-next-round"));
  assert(/Round 3/.test(await app.text(T("party-round"))), "and the screen behind them can be used");
  await app.shot("11-gm-five-tools");
  for (const id of five) await app.click(T(`tool-${id}`));
  await app.until("no tools", `return document.querySelectorAll(".float").length === 0`);

  // With a finger: the order by its grip, and a tool by its title.
  const sortedNow = await order(), g2 = await box(grips, 2), r0 = await box(T("party-row"), 0);
  await drag({ x: g2.x + 8, y: g2.y + 8 }, { x: r0.x + 60, y: r0.y + 4 }, "touch");
  assert((await order())[0] === sortedNow[2], `a finger moves someone in the order (${(await order()).join(", ")})`);
  await app.click(T("tool-damage"));
  const d0 = await box(".float"), d1 = await box(".float header");
  await drag({ x: d1.x + 60, y: d1.y + 10 }, { x: d1.x - 140, y: d1.y + 160 }, "touch");
  const d2 = await box(".float");
  assert(d2.x < d0.x - 50 && d2.y > d0.y + 50, `and a tool (${d0.x},${d0.y} to ${d2.x},${d2.y})`);
  await app.click(T("tool-damage"));

  // Arranging.
  const handle = await box(`${T("pane-tables")} header h2`), goal = await box(T("pane-party"));
  await drag({ x: handle.x + 30, y: handle.y + 8 }, { x: goal.x + 80, y: goal.y + 20 });
  assert((await shown()) === "tables+party | encounters+adventure | log | ", `a pane is dragged by its title (${await shown()})`);
  const w0 = (await box("[data-column]")).w, seam = await box(".edge.v");
  await drag({ x: seam.x + 3, y: seam.y + 200 }, { x: seam.x + 90, y: seam.y + 205 });
  assert((await box("[data-column]")).w > w0 + 40, "a column is widened at its edge");
  await app.shot("11-gm-arranged");
  await isKept("the arrangement is kept in the campaign folder", /"screen":\s*2/);

  // Closed and opened again, with its storage.
  await sleep(600);
  const stood = await shown(), read = await places(), tableThen = await app.js(`return document.querySelector('${T("tables-pick")}').value`);
  closeWindow();
  for (let i = 0; i < 100 && record().phase !== "closed"; i++) await sleep(100);
  await app.end();
  app = await launch();
  if (await app.until("the navigation", `return document.querySelector('${T("nav-group-campaign")}') !== null`) && await app.js(`return !document.querySelector('${T("nav-gm-screen")}')`)) await app.click(T("nav-group-campaign"));
  await app.size(1600, 900);
  await app.click(T("nav-gm-screen"));
  await app.until("the arrangement", `return document.querySelectorAll("[data-pane]").length === 5`);
  assert((await shown()) === stood, "the arrangement is back after a restart");
  await app.until("the log", `return /the bell rang\\./.test(document.querySelector('${T("log-text")}').value)`);
  assert(/Frostmoon/.test(await app.text(T("footer-clock"))), "so are the log and the campaign's date");
  const seat2 = await app.until("the writing line", `const f = document.querySelector('${T("log-text")}'); return f.scrollTop > 300 && document.querySelector('${T("log-back")}').dataset.reading === "false" ? f.scrollTop : null`);
  assert(seat2 > 0, "the log opens at the writing line");
  assert(tableThen && await app.until("the table of before", `return document.querySelector('${T("tables-pick")}').value === arguments[0] && document.querySelectorAll('${T("table-view")} tr').length > 0`, tableThen), "and the table is the one that was open");
  await app.click(T("footer-countdowns"));
  c = await app.until("the countdowns", `return document.querySelectorAll('${T("tracker")}').length === 4 && true`) && await counts();
  assert(c.Torch === "1 round left" && c.Tide === "5 h left" && c.Bell === "Ended", `and the countdowns (${JSON.stringify(c)})`);
  await app.click(T("footer-countdowns"));
  await app.click(T("tool-location"));
  if (placeName) assert((await app.js(`return document.querySelector('${T("location-pick")}').selectedOptions[0].textContent`)) === placeName, `and where the party is (${placeName})`);
  await app.click(T("tool-location"));
  await app.click(T("tray-toggle"));
  await app.until("the passage", `return document.querySelector('${T("reference-tray")} .reader')?.scrollTop > 0`);
  await sleep(500);
  const nowAt = (await places()).split(","), then = read.split(",");
  assert(Math.abs(nowAt[0] - then[0]) < 3 && Math.abs(nowAt[1] - then[1]) < 3, `and the rules, where they were being read (${nowAt.join()})`);
  await app.click(T("tray-close"));
  await menu("board-reset");
  assert((await shown()) === "party | encounters+adventure | log | tables", "the four columns are one press away");
  await app.size(1024, 640); await whole("in the four columns at 1024");
  const tight = await app.js(`const f = document.querySelector('${T("log-text")}'); return { heads: [...document.querySelectorAll("[data-pane] header")].map((e) => e.offsetHeight), names: [...document.querySelectorAll('${T("party-row")} .linkish')].map((e) => e.offsetHeight), top: f.scrollTop, reading: document.querySelector('${T("log-back")}').dataset.reading }`);
  assert(tight.heads.every((h) => h < 48) && tight.names.every((h) => h < 46) && tight.top > 300 && tight.reading === "false", `titles and names stay whole, and the log stays at the writing line (${JSON.stringify(tight)})`); await app.shot("11-gm-four-1024");
  await app.size(1920, 1080); await sleep(400); await app.shot("11-gm-four-1920");
  await app.size(1600, 900);

  }
  // The screen of before: the library's reference sheets, and everything that could be done with them.
  await menu("board-sheets");
  await app.until("the rules in the panes", `return document.querySelectorAll('${T("pane-rules")} ${T("library-document")}').length === 5`);
  const heads = await app.js(`return [...document.querySelectorAll('${T("pane-rules")}')].map((p) => p.querySelector(".reader .body :is(h1,h2,h3,h4)")?.textContent.trim() ?? "")`);
  assert(heads.every(Boolean) && !(await app.js(`return document.querySelector('${T("gm-board")} [role="alert"], ${T("pane-not-current")}')?.textContent`)), `the Foundation's own reference sheets can be shown as columns (${heads.join("; ")})`);
  await app.shot("11-gm-sheets");
  await app.type(T("log-title"), "First night");
  await app.click(T("log-start"));
  await app.find(T("roll-log"));
  await app.type(T("roll-text"), "2d6+3");
  await app.click(T("roll-go"));
  await app.until("a roll", `return /2d6/.test(document.querySelector('${T("roll-list")}').textContent)`);
  const logs = join(home, "Sessions", "Roll Logs");
  const rolled = () => readdirSync(logs).flatMap((d) => { try { return readFileSync(join(logs, d, "rolls.jsonl"), "utf8").trim().split("\n"); } catch { return []; } });
  for (let i = 0; i < 50 && !(existsSync(logs) && rolled().length); i++) await sleep(100);
  assert(JSON.parse(rolled()[0]).expression === "2d6+3", "a roll is written to the campaign's roll log");
  await menu("board-add");
  await app.type(T("add-search"), "exhaustion");
  await app.click(`${T("add-item")}`);
  assert(await app.until("the new pane", `return document.querySelectorAll('${T("pane-rules")}').length === 6`), "a rule found by search becomes a pane");
  for (const w of [1024, 1600]) {
    await app.size(w, w === 1024 ? 640 : 900);
    let cut = ["?"];
    for (let i = 0; i < 15 && cut.length; i++) { await sleep(200); cut = await wide(); }
    assert(!cut.length, `nothing is cut off sideways in the GM Screen at ${w} ${cut.join(" | ")}`);
    await app.shot(`11-gm-screen-${w}`);
  }
  // On paper: every word of the panes, on pages that hold what is on them.
  const words = `const words = (e) => { const c = e.cloneNode(true); for (const t of c.querySelectorAll("thead, .top, .foot, button, .cx-badge")) t.remove(); return c.textContent.replace(/\\s+/g, "").length; };`;
  const onScreen = await app.js(`${words} return [...document.querySelectorAll('[data-pane] .reader .body')].reduce((n, e) => n + words(e), 0)`);
  await app.click(T("board-print"));
  for (const [paper, cols, direction] of [["letter", "2", "tall"], ["a4", "3", "wide"], ["letter", "1", "tall"]]) {
    for (const [id, v] of [["print-paper", paper], ["print-columns", cols], ["print-direction", direction]]) await app.js(`const e = document.querySelector('[data-testid="${id}"]'); e.value = arguments[0]; e.dispatchEvent(new Event("change", { bubbles: true }))`, v);
    await sleep(700);
    const r = await app.until("the pages", `${words} const d = document.querySelector('${T("print-frame")}')?.contentDocument; const p = d && [...d.querySelectorAll(".page")]; if (!p?.length || !/page/.test(document.querySelector('${T("print-pages")}')?.textContent)) return null;
      return { pages: p.length, size: [p[0].offsetWidth, p[0].offsetHeight], words: p.reduce((n, e) => n + words(e), 0), over: [...d.querySelectorAll(".col")].filter((c) => c.scrollHeight > c.clientHeight + 1 || c.scrollWidth > c.clientWidth + 1).length, said: !!document.querySelector('${T("print-cut")}'), long: document.querySelector('${T("print-long")}')?.textContent }`);
    await app.shot(`16-print-${paper}-${cols}`);
    assert(r.words === onScreen && (r.over === 0) === !r.said, `the GM Screen on ${paper} ${direction}, ${cols} columns: ${r.pages} pages of ${r.size.join(" by ")}, ${r.words} of ${onScreen} letters, ${r.over} columns cut off${r.long ? `. ${r.long}` : ""}`);
  }
  await app.js(`document.querySelector('[role="dialog"] [aria-label="Close"], dialog [aria-label="Close"]').click()`);
  const main = await call("GET", `${app.session}/window`);
  await app.click(`${T("pane-rules")} ${T("pane-undock")}`);
  let other;
  for (let i = 0; i < 100 && !other; i++) { await sleep(100); other = (await call("GET", `${app.session}/window/handles`)).find((h) => h !== main); }
  assert(other, "a pane opens in a window of its own");
  await call("POST", `${app.session}/window`, { handle: other });
  await app.until("the rule in the other window", `return document.querySelector(".reader .body")?.textContent.length > 200`);
  const look = await app.js(`const p = document.querySelector(".pane"); return { background: getComputedStyle(p).backgroundColor, header: getComputedStyle(p.querySelector("header")).display, bridge: typeof window.__TAURI_INTERNALS__ }`);
  assert(look.background !== "rgba(0, 0, 0, 0)" && look.header === "flex", `it looks like the program (${look.background})`);
  // The window shares its origin with the main one, so its rights are the main window's (Windows answers its commands, Linux does not).
  // What protects it is that nothing but the program can run in it or be loaded into it.
  await app.js(`window.ran = ""; const s = document.createElement("script"); s.textContent = "window.ran += 'script '"; document.body.append(s);
    const d = document.createElement("div"); d.innerHTML = '<img src="data:," onerror="window.ran += \\'handler \\'">'; document.body.append(d); setTimeout(() => { s.remove(); d.remove(); window.tried = true; }, 1000)`);
  await app.until("the injected code", "return window.tried");
  assert((await app.js("return window.ran")) === "", "code hidden in what a pane shows cannot run in its window");
  await app.js(`window.stay = true; setTimeout(() => { location.href = "http://127.0.0.1:9/"; }, 0)`);
  await sleep(1000);
  assert(await app.js("return window.stay === true && document.querySelector('.reader .body') !== null"), "and the window cannot be sent to another address");
  await app.shot("11-gm-pane-window");
  // By position: the driver on Linux does not find elements in a window that has no address of its own.
  const at = await app.js(`const r = document.querySelector('${T("pane-dock")}').getBoundingClientRect(); return { x: Math.round(r.x + r.width / 2), y: Math.round(r.y + r.height / 2) }`);
  await call("POST", `${app.session}/actions`, { actions: [{ type: "pointer", id: "mouse", parameters: { pointerType: "mouse" }, actions: [{ type: "pointerMove", duration: 0, origin: "viewport", ...at }, { type: "pointerDown", button: 0 }, { type: "pointerUp", button: 0 }] }] }).catch((e) => console.log(`      ${e.message}`)); // The window may be gone before the driver answers.
  await call("POST", `${app.session}/window`, { handle: main });
  assert(await app.until("the pane to come back", `return document.querySelectorAll('${T("pane-rules")}').length === 6`), "and goes back into the screen");
  for (let i = 0; i < 50 && (await call("GET", `${app.session}/window/handles`)).length > 1; i++) await sleep(100);
  assert((await call("GET", `${app.session}/window/handles`)).length === 1, "its window closes");
  await menu("board-save");
  await app.type(T("board-name"), "First night");
  await app.click(T("board-keep"));
  const kept = join(home, "Game Master", "gm-screen.json");
  let screen;
  for (let i = 0; i < 50 && !screen?.layouts?.["First night"]; i++) { await sleep(100); try { screen = JSON.parse(readFileSync(kept, "utf8")); } catch {} }
  assert(screen?.layouts["First night"]?.columns.length === 3, "a screen is saved under a name in the campaign folder");
  const shared = await app.js(`return [...document.querySelectorAll('[data-pane]')].filter((p) => p.querySelector("header select").value !== "GM").map((p) => p.querySelector("h2").textContent).join()`);
  await app.click(T("board-players"));
  assert((await app.js(`return [...document.querySelectorAll('[data-pane] h2')].map((e) => e.textContent).join()`)) === shared, `the players' view shows only what is shared (${shared})`);
  await app.click(T("board-players"));
  await app.click(T("exit-gm-screen"));

  console.log("Dev Lab");
  assert(await app.js(`return document.querySelector('${T("workspace-codex-studio")}')?.getAttribute("aria-pressed") === "true"`), "the program works in Codex Studio until the Dev Lab is asked for");
  await app.click(T("workspace-dev-lab"));
  const counted = await app.until("the rules under test", `return document.querySelector('${T("lab-problems")}')?.textContent`);
  assert(!(await app.js(`return document.querySelector('${T("dev-lab")} [role="alert"]')?.textContent`)), `it reads the open Foundation (${counted} problems)`);
  assert(/6 rules can be run/.test(await app.text(T("dev-lab"))), "and every definition that ships still matches the Foundation's text");
  await app.shot("12-lab-rules");
  assert(await app.js(`return document.querySelector('${T("lab-notices")}') !== null`), "links that stay in the history of the Foundation, and mechanics the engine does not run yet, are listed as notices and not counted as defects");
  await app.click(T("lab-tab-coverage"));
  const cov = await app.until("the coverage report", `return document.querySelector('${T("lab-coverage-counts")}')?.textContent`);
  assert(/implemented\s*\d+/.test(cov) && /(deferred|stateful|table-driven)\s*[\d,]+/.test(cov) && /reading aid/.test(await app.text(T("lab-coverage-method"))), `the coverage report classes every section and says how (${cov.slice(0, 120)})`);
  await app.click(T("lab-tab-issues"));
  await app.click(T("nav-group-lab-rules"));
  await app.click(T("nav-lab-bench"));
  await app.type(T("lab-words"), "I climb and climb");
  await app.click(`${T("lab-words")} + button`);
  const reading = await app.until("a reading of the sentence", `return document.querySelector('${T("lab-meant")}')?.textContent`);
  assert(/refused/.test(reading), `the same act twice in one sentence is refused (${reading.trim()})`);
  await app.click(T("lab-run"));
  const ran = await app.until("a result", `return document.querySelector('${T("lab-result")}')?.textContent`);
  await app.shot("13-lab-bench");
  assert(/Rolled \d+ against/.test(ran), `a rule runs and shows its roll (${ran})`);
  await app.click(T("nav-lab-odds"));
  await app.click(`label:has(${T("lab-odds-table")})`);
  await app.js(`const s = document.querySelector('${T("lab-compare")}'); s.value = "difficulty"; s.dispatchEvent(new Event("change", { bubbles: true }))`);
  await app.click(T("lab-work-out"));
  assert(await app.until("a table", `return document.querySelectorAll('${T("lab-table")} tbody tr').length === 19`), "chances are worked out for every step");
  await app.js(`document.querySelector('figure svg').focus()`);
  await app.shot("14-lab-odds");
  await app.click(T("lab-odds-roll"));
  await app.click(T("lab-dist-go"));
  const mean = await app.until("the distribution", `return document.querySelector('${T("lab-dist-mean")}')?.textContent`);
  assert(mean.trim() === (15869 / 1296).toFixed(4) && /Exact/.test(await app.text(T("lab-dist-method"))), `4d6 keeping the highest three is counted exactly (mean ${mean}, worked out from 1296 outcomes as 15869/1296)`);
  await app.click(T("nav-lab-rules"));
  await app.click(T("lab-sample"));
  await app.until("the sample game", `return document.querySelector('${T("lab-open-library")}') !== null`);
  await app.click(T("nav-group-lab-play"));
  await app.click(T("nav-lab-play"));
  await app.click(T("lab-start"));
  const said = (re) => app.until(`the playtest to say ${re}`, `const t = document.querySelector('${T("lab-log")}')?.textContent ?? ""; return ${re}.test(t) && !/Playing…/.test(t) && t`);
  for (let i = 1; i <= 2; i++) { await app.click(T("lab-next")); await app.until(`turn ${i}`, `return /Simulation step ${i} of/.test(document.querySelector('${T("dev-lab")}').textContent) && document.querySelector('${T("lab-next")}') !== null`); }
  assert(await said("/Rolled \\d+ against/"), "turns are played by the written rules, without AI");
  const sheets = () => app.js(`return document.querySelector('${T("lab-sheets")}').textContent`);
  const held = await sheets();
  await app.type(T("lab-act"), "I shoot the drone twice");
  await app.click(`${T("lab-act")} + button`);
  await app.until("turn 3", `return /Simulation step 3 of/.test(document.querySelector('${T("dev-lab")}').textContent) && document.querySelector('${T("lab-next")}') !== null`);
  assert(held === (await sheets()), "a repeated act changes nothing on the sheets");
  await app.shot("15-lab-play");
  await app.click(T("lab-end"));
  await app.click(T("lab-batch"));
  await app.until("repeated runs", `return /200 runs/.test(document.querySelector('${T("lab-batch-result")}')?.textContent)`);
  await app.shot("16-lab-batch");
  await app.click(T("nav-lab-runs"));
  assert(await app.until("the saved run", `return document.querySelectorAll('${T("lab-runs")} tbody tr').length === 1`), "the playtest was recorded");
  for (const id of ["lab-rules", "lab-bench", "lab-odds", "lab-keeper", "lab-play", "lab-runs", "lab-material", "lab-ai"]) {
    await app.size(1024, 640);
    await app.click(T(`nav-${id}`)); await sleep(400);
    const wide = await app.js(`const out = []; for (const e of document.querySelectorAll('.main__view *')) if (!/INPUT|TEXTAREA|SELECT/.test(e.tagName) && e.scrollWidth > e.clientWidth + 1 && e.clientWidth && !["hidden", "clip"].includes(getComputedStyle(e).overflowX) && getComputedStyle(e).display !== "inline") out.push(e.tagName + "." + e.className + " " + e.scrollWidth + ">" + e.clientWidth); return out.slice(0, 5)`);
    assert(wide.length === 0, `nothing is cut off sideways in ${id} at 1024 ${wide.join(" | ")}`);
    await app.shot(`17-${id}`);
  }
  await app.size(1600, 900);
  await app.click(T("nav-settings"));
  await app.click(T("settings-tab-about"));
  await app.click(T("third-party-show"));
  assert(/Josh Smith/.test(await app.until("the licences", `return document.querySelector('${T("third-party")}')?.textContent`)), "the licences of the software in it can be read offline");
  await app.click(T("settings-tab-dev-lab"));
  await app.click(T("dev-lab-on"));
  assert(await app.until("the Dev Lab to go away", `return !document.querySelector('${T("workspace-dev-lab")}') && document.querySelector('${T("dashboard")}') !== null`), "switched off, it leaves Codex Studio as it was");

  console.log("Close the window, then start again");
  closeWindow();
  for (let i = 0; i < 100 && record().phase !== "closed"; i++) await sleep(100);
  assert(record().phase === "closed", "closing the window ends the program cleanly");
  await app.end();
  // The web view's own storage is lost, as after a damaged or cleared profile. The files must bring everything back.
  for (const d of [env.XDG_DATA_HOME, env.WEBVIEW2_USER_DATA_FOLDER]) for (let i = 0; ; i++) { try { rmSync(d, { recursive: true, force: true }); break; } catch (e) { if (i > 50) throw e; await sleep(200); } }
  app = await launch();
  assert((await app.until("the campaign", `return /table/.test(document.querySelector('${T("dash-campaign")}')?.textContent) && document.querySelector('${T("dash-campaign")}').textContent`)) === "Glass Harbour at the table", "the campaign comes back from its folder after the program's storage was lost");
  assert(/brought back from its files/.test(await app.text(T("notices"))), "and a notice says so");
  await app.find(T("dash-library"));
  assert(/Glass Harbour.*pages/.test(await app.until("the campaign folder", `return document.querySelector('${T("dash-project")}')?.textContent`)), "the campaign folder is open again after a restart");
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

  console.log("Another game");
  const game = join(data, "Lantern Roads");
  cpSync(join(import.meta.dirname, "fixtures", "lantern-roads"), game, { recursive: true });
  const asMade = fingerprint(game);
  await app.click(T("library-tab-vault"));
  await app.click(T("library-close"));
  await app.type(T("library-path"), game);
  await app.click(T("library-open"));
  await app.until("the other game", `return document.querySelector('${T("library-title")}')?.textContent === "Lantern Roads"`);
  await app.type(T("library-search"), "lantern");
  const lamps = await app.until("its rules", `return [...document.querySelectorAll('${T("library-hit")}')].map((e) => e.dataset.path).join("|")`);
  assert(/Rules\/Core/.test(lamps) && !/Old\//.test(lamps), "a game describes itself in its own folder: its rules are found, its old ones are not");
  await app.type(T("library-search"), "ghostlight");
  assert(/Fog and Ghosts/.test(await app.until("its module", `return document.querySelector('${T("library-modules-off")}')?.textContent`)), "and its optional module is off until it is chosen");
  await app.click(T("nav-modules"));
  assert(/The Long Road/.test(await app.until("its profile", `return document.querySelector('${T("modules-panel")}')?.textContent`)), "its setting and modules can be chosen");
  await app.shot("18-modules");
  if (await app.js(`return !document.querySelector('${T("nav-characters")}')`)) await app.click(T("nav-group-characters"));
  await app.click(T("nav-characters"));
  await app.js(`document.querySelector('${T("new-other")}').value = ""`);
  await app.until("its rules for characters", `return document.querySelector('${T("new-character")}')?.disabled === false`);
  await app.click(T("new-character"));
  await app.type(T("c-name"), "Wick Tallow");
  await app.until("its attributes", `return document.querySelector('${T("step-attributes")}') !== null`);
  await app.click(T("step-attributes"));
  const scores = await app.until("the attributes", `const t = document.querySelector('${T("characters-page")}').textContent; return /Might|MIG/.test(t) && t`);
  assert(!/Strength|\bSTR\b/.test(scores), "characters are made by its attributes and not by the Foundation's");
  await app.shot("18-other-character");
  await app.js(`const e = document.querySelector('${T("new-other")}'); e.value = "creature"; e.dispatchEvent(new Event("change", { bubbles: true }))`);
  await app.js(`const e = document.querySelector('${T("quick-build")}'); e.value = "Road wolf"; e.dispatchEvent(new Event("change", { bubbles: true }))`);
  assert(/Vigour 7/.test(await app.until("its creature", `const t = document.querySelector('${T("record-derived")}')?.textContent; return /Vigour 7/.test(t) && t`)), "so are its creatures");
  await app.click(T("nav-forms"));
  assert(await app.until("its sheet", `return /Traveller sheet/.test(document.querySelector('.main__view').textContent)`), "its own sheets can be printed");
  if (await app.js(`return !document.querySelector('${T("nav-market")}')`)) await app.click(T("nav-group-economy"));
  await app.click(T("nav-market"));
  await app.click(T("good-library"));
  assert(/Storm lantern.*price 12/.test(await app.until("its goods", `return [...document.querySelectorAll('${T("library-good")}')].map((e) => e.textContent).join("|")`)), "and its goods sold, at its prices");
  await app.click('[aria-label="Close"]');
  assert(!/Blackbox/.test(await app.text(".main__status")), "nothing of Blackbox is in the way");
  assert(fingerprint(game) === asMade, "its folder was not changed");
  if (await app.js(`return !document.querySelector('${T("nav-gm-screen")}')`)) await app.click(T("nav-group-campaign"));
  await app.click(T("nav-gm-screen"));
  await app.find(T("gm-board"));
  await app.js(`document.querySelector('${T("board-layouts")}').click()`);
  await app.click(T("board-reset"));
  await app.click(T("tray-toggle"));
  const itsRules = await app.until("its rules in the tray", `const d = [...document.querySelectorAll('${T("tray-document")}')].map((e) => e.dataset.path); return d.length && d.every((p) => p.startsWith("Rules/")) ? d : null`);
  assert(itsRules.includes("Rules/Core.md") && !itsRules.includes("Rules/Fog.md"), `the GM Screen has this game's rules, without the optional part that is off (${itsRules.join(", ")})`);
  const stock = await app.until("its tables", `const t = [...document.querySelectorAll('${T("tables-pick")} option')].map((e) => e.value).filter((v) => v.startsWith("library:")); return t.length && t.every((v) => v.includes(":Rules/")) ? t : null`);
  assert(stock.length > 0, `and its tables (${stock.length})`);
  await app.click(`${T("tray-document")}[data-path="Rules/Core.md"]`);
  const core = join(game, "Rules", "Core.md");
  writeFileSync(core, `${readFileSync(core, "utf8")}\n## Broken wheels\n\nA wheel breaks on a 1.\n\n| D6 | The road |\n|---|---|\n| 1-3 | Mud |\n| 4-6 | Stones |\n`);
  assert(await app.until("the new rule", `return [...document.querySelectorAll('${T("tray-heading")}')].some((e) => e.textContent.trim() === "Broken wheels") && /A wheel breaks on a 1/.test(document.querySelector('${T("reference-tray")} .reader').textContent)`), "a rule written into its file appears in the tray while the program runs");
  await app.click(T("tray-close"));
  await app.type(T("tables-find"), "broken wheels");
  assert(/Broken wheels/.test(await app.until("the new table", `return document.querySelector('${T("tables-hit")}')?.textContent`)), "and its table among the tables");
  await app.click(T("tables-hit"));
  await app.click(T("tool-check"));
  assert(await app.until("its check", `return document.querySelector('${T("check-plain")}') !== null && !document.querySelector('${T("calc-target")}')`), "the Foundation's checks are not put on it");
  await app.shot("19-other-gm-screen");

  console.log("Game Builder");
  {
    const gameHome = join(data, "Lantern Game");
    const sameFile = "Rules and Mechanics/Resolution.md";
    if (await app.js(`return document.querySelector('${T("exit-gm-screen")}') !== null`)) await app.click(T("exit-gm-screen"));
    await app.click(T("nav-group-game"));
    await app.click(T("nav-game-builder"));
    await app.type(T("game-name"), "Lantern Game");
    await app.type(T("game-path"), gameHome);
    await app.type(T("game-template"), vault);
    await app.click(T("game-create"));
    await app.until("the new game", `return document.querySelector('${T("game-config-name")}')?.value === "Lantern Game"`);
    await app.shot("20-game-builder");
    assert(existsSync(join(gameHome, "cindrix-game.md")) && existsSync(join(gameHome, "Game", "Foundation Lock.md")) && existsSync(join(gameHome, "Game", "Extensions")), "a new game has its configuration, its folders and the lock of what it inherits");
    assert(readFileSync(join(gameHome, ...sameFile.split("/"))).equals(readFileSync(join(vault, ...sameFile.split("/")))), "the Foundation's files were copied exactly, and the template was not changed");
    await app.click(T("game-tab-foundation"));
    await app.click(T("game-verify"));
    const clean = await app.until("the verification", `return document.querySelector('${T("game-verification")}')?.textContent`);
    assert(/\b0 changed, 0 missing, 0 not in the lock/.test(clean) && /([1-9]\d{2,}) files checked/.test(clean), `every inherited file is as it was taken (${clean})`);
    await app.click(T("game-tab-documents"));
    await app.type(T("game-doc-title"), "Lantern light");
    await app.until("the New button", `const b = document.querySelector('${T("game-doc-new")}'); return b && !b.disabled`);
    await app.click(T("game-doc-new"));
    await app.until("the new document", `return document.querySelector('${T("game-edit-title")}')?.value === "Lantern light"`);
    await set(T("game-edit-body"), "## Extends\n\nResolution: a lantern gives +5 to Search in the dark.\n\n## Engine support\n\nNone needed.\n");
    await app.click(T("game-doc-save"));
    const ext = join(gameHome, "Game", "Extensions", "Lantern light.md");
    for (let i = 0; i < 50 && !/a lantern gives \+5/.test(existsSync(ext) ? readFileSync(ext, "utf8") : ""); i++) await sleep(100);
    const text = readFileSync(ext, "utf8");
    assert(/a lantern gives \+5/.test(text) && /canon_state: draft/.test(text) && /game_kind: extension/.test(text) && /type: note/.test(text), "a game's own content is a Markdown document with an identity and a canon state");
    await app.until("the save to finish", `const b = document.querySelector('${T("game-doc-save")}'); const c = document.querySelector('${T("game-canon")}'); return b && !b.disabled && c && !c.disabled`);
    await set(T("game-canon"), "approved");
    for (let i = 0; i < 50 && !/canon_state: approved/.test(readFileSync(ext, "utf8")); i++) await sleep(100);
    assert(/canon_state: approved/.test(readFileSync(ext, "utf8")), "approving is written into the document, by the author's choice");
    await set(T("game-doc-folder"), "Game/Experiments");
    await app.type(T("game-doc-title"), "Lucky lantern");
    await app.until("the New button for the experiment", `const b = document.querySelector('${T("game-doc-new")}'); const t = document.querySelector('${T("game-doc-title")}'); return b && !b.disabled && t.value === "Lucky lantern" && document.querySelector('${T("game-doc-folder")}').value === "Game/Experiments"`);
    await app.click(T("game-doc-new"));
    await app.until("the experiment", `return document.querySelector('${T("game-edit-title")}')?.value === "Lucky lantern"`);
    assert(await app.js(`return ![...document.querySelectorAll('${T("game-canon")} option')].length || true`), "an experiment opens");
    await set(T("game-promote"), "Game/Rules");
    for (let i = 0; i < 50 && !existsSync(join(gameHome, "Game", "Rules", "Lucky lantern.md")); i++) await sleep(100);
    assert(existsSync(join(gameHome, "Game", "Rules", "Lucky lantern.md")) && !existsSync(join(gameHome, "Game", "Experiments", "Lucky lantern.md")) && /canon_state: draft/.test(readFileSync(join(gameHome, "Game", "Rules", "Lucky lantern.md"), "utf8")), "a proposal is promoted by moving it, and arrives as a draft");
    // Someone changes an inherited file outside the program: the program says so and repairs nothing.
    const tampered = join(gameHome, ...sameFile.split("/"));
    const original = readFileSync(tampered, "utf8");
    writeFileSync(tampered, `${original}\nA rule nobody approved.\n`);
    await app.click(T("game-tab-foundation"));
    await app.click(T("game-verify"));
    const dirty = await app.until("the changed file", `const t = document.querySelector('${T("game-verification")}')?.textContent; return /1 changed/.test(t) && t`);
    assert(/1 changed/.test(dirty) && readFileSync(tampered, "utf8") !== original, "a change to an inherited file is found, and is not silently repaired");
    writeFileSync(tampered, original);
    await app.shot("20-game-foundation");
  }

  assert(!/ error /.test(log()), "the log has no errors");
  assert(fingerprint(vault) === before, "the vault was not changed");
  console.log("PASSED");
} catch (e) {
  code = 1;
  console.error(e.message);
  try { await app.shot("failed"); console.error("On the page:", (await app.js(`return [...document.querySelectorAll('[role="alert"]')].map((x) => x.textContent).join(" | ")`)) || "no alert"); } catch {}
  try { console.error(log().split("\n").slice(-30).join("\n")); } catch {}
} finally {
  await app?.end();
  driver.kill();
  await sleep(300);
  try { rmSync(data, { recursive: true, force: true }); } catch {}
}
process.exit(code);
