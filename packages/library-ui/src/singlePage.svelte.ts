/** One page, or one section of it, for a pane. It keeps its own place, apart from the Library view. */
import { asError, type DocumentView, type VaultClient } from "./client";

export interface PagePlace { path: string; anchor: string }

/** Only the section under a heading: up to the next heading of the same level or higher. */
export function sectionHtml(html: string, anchor: string): string | null {
  const body = new DOMParser().parseFromString(html, "text/html").body;
  const start = body.querySelector(`#${CSS.escape(`sec-${anchor}`)}`);
  if (!start || !/^H[1-6]$/.test(start.tagName)) return null;
  const level = +start.tagName[1];
  let out = start.outerHTML;
  for (let n = start.nextElementSibling; n && !(/^H[1-6]$/.test(n.tagName) && +n.tagName[1] <= level); n = n.nextElementSibling) out += n.outerHTML;
  return out;
}

export class SinglePage {
  document = $state.raw<DocumentView | null>(null);
  target = $state.raw<{ anchor: string | null }>({ anchor: null });
  problem = $state("");
  choices = $state.raw<string[]>([]);
  place = $state.raw<PagePlace | null>(null);
  private back = $state.raw<PagePlace[]>([]);
  readonly canGoBack = $derived(this.back.length > 0);
  /** Something shown here is for the GM only. */
  readonly gmOnly = $derived.by(() => {
    const d = this.document;
    return !!d && (d.class.audience === "GM" || d.sections.some((s) => s.class.audience === "GM" && d.html.includes(`id="sec-${s.anchor}"`)));
  });
  private turn = 0;
  /** `whole` shows the page around the section. */
  whole = $state(false);

  constructor(readonly client: VaultClient | null, private readonly vault: () => string | null) {}

  async show(place: PagePlace, remember = false) {
    const vault = this.vault();
    if (!vault || !this.client) return;
    const turn = ++this.turn;
    try {
      const d = await this.client.document(vault, place.path);
      if (turn !== this.turn) return;
      if (remember && this.place) this.back = [...this.back, this.place].slice(-30);
      const part = place.anchor && !this.whole ? sectionHtml(d.html, place.anchor) : null;
      const own = d.sections.find((s) => s.anchor === place.anchor);
      this.problem = place.anchor && !own ? "That section is no longer in this page. The whole page is shown." : "";
      this.choices = [];
      this.place = place;
      // The section's own standing, which can differ from its page's.
      this.document = part ? { ...d, html: part, class: own?.class ?? d.class } : d;
      this.target = { anchor: part ? null : place.anchor || null };
    } catch (e) { if (turn === this.turn) { this.document = null; this.problem = `${place.path}: ${asError(e).message}`; } }
  }
  async goBack() {
    const last = this.back.at(-1);
    if (!last) return;
    this.back = this.back.slice(0, -1);
    await this.show(last);
  }
  async follow(data: DOMStringMap) {
    if (data.doc) return this.show({ path: data.doc, anchor: data.anchor ?? "" }, true);
    if (data.choices) this.choices = data.choices.split("\n");
    else if (data.external) this.problem = `A web address: ${data.external}. Open it from the Library.`;
  }
}
