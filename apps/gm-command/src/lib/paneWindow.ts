/**
 * A pane in a window of its own. The window is empty and runs nothing: this window draws into it, so the pane goes on
 * using the same campaign, sounds and rolls. The shell opens such windows and no others (`open_main_window`).
 * It shares this window's origin, so it is not a boundary: on Windows a command sent from it is answered. The content
 * policy lets no code run in it but the program's, and it cannot be sent to an address.
 */
import { mount, unmount, type Component } from "svelte";

/** The shell closes a window that takes this title. A page may not close a window on every system. */
const CLOSE = "cindrix:close-pane";

export interface PaneWindow { close(): void; focus(): void; title(text: string): void }

function copyLook(from: Document, to: Document) {
  for (const a of from.documentElement.attributes) to.documentElement.setAttribute(a.name, a.value);
  // Rule by rule: the content policy does not allow style text from a page that did not come with it.
  for (const sheet of from.styleSheets) {
    let rules: CSSRuleList;
    try { rules = sheet.cssRules; } catch { continue; }
    const style = to.createElement("style");
    to.head.append(style);
    for (const r of rules) try { style.sheet!.insertRule(r.cssText, style.sheet!.cssRules.length); } catch { /* A rule this web view cannot read back. */ }
  }
  to.body.style.cssText = "margin:0;height:100vh;overflow:hidden;display:flex;flex-direction:column";
}

/** Null when the system did not open a window. `left` runs when the user closes it, with its last size. */
export function openPaneWindow<P extends Record<string, unknown>>(what: Component<P>, props: P, title: string, size: { width: number; height: number }, left: (size: { width: number; height: number }) => void): PaneWindow | null {
  const w = window.open("about:blank", "_blank", `popup,width=${Math.round(size.width)},height=${Math.round(size.height)}`);
  if (!w) return null;
  const doc = w.document;
  doc.title = title;
  copyLook(document, doc);
  const look = new MutationObserver(() => { try { for (const a of document.documentElement.attributes) doc.documentElement.setAttribute(a.name, a.value); } catch { /* The window has gone. */ } });
  look.observe(document.documentElement, { attributes: true });
  const app = mount(what, { target: doc.body, props });
  let last = size, done = false;
  const end = (byUser: boolean) => {
    if (done) return;
    done = true;
    clearInterval(watch); look.disconnect();
    void unmount(app);
    if (byUser) left(last);
  };
  const watch = setInterval(() => {
    let closed = true;
    try { closed = w.closed; if (!closed && w.innerWidth > 0) last = { width: w.innerWidth, height: w.innerHeight }; } catch { /* Gone. */ }
    if (closed) end(true);
  }, 400);
  w.addEventListener("pagehide", () => end(true));
  return {
    close() { end(false); try { doc.title = CLOSE; w.close(); } catch { /* Already gone. */ } },
    focus() { try { w.focus(); } catch { /* Already gone. */ } },
    title(text) { try { doc.title = text; } catch { /* Already gone. */ } },
  };
}
