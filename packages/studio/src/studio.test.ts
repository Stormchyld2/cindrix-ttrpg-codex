import { flushSync, mount, unmount } from "svelte";
import type { DocumentView, Summary, VaultClient } from "@cindrix/library-ui";
import { beforeEach, describe, expect, it } from "vitest";
import type { KnownProject, ProjectClient } from "./client";
import { Studio } from "./studio.svelte";
import Outline from "./Outline.svelte";
import World from "./World.svelte";

const known = (id: string, over: Partial<KnownProject> = {}): KnownProject => ({ id, path: `/c/${id}`, name: id, project_type: "campaign", description: null, modified_at: "", problem: null, ...over });
const vault = (id: string) => ({ id: `v-${id}`, title: id, documents: 1, available: true, access: "read-write", problems: {}, standings: {}, library: null }) as unknown as Summary;
let sources: Record<string, string>;
let calls: string[];
let refuse = "";

const page = (p: string) => ({ id: p, document_type: "location", title: p.split("/").pop()!.replace(".md", ""), relative_path: p, body: sources[p], source: sources[p], metadata_yaml: "", metadata: [], source_hash: `h:${sources[p]}` });
function clients() {
  const project: ProjectClient = {
    async call<T>(op: string) { calls.push(op); return (op === "list_projects" ? [known("ash"), known("bay")] : op === "get_templates" ? { templates: [], issues: [], user_templates_dir: "" } : null) as T; },
    async in<T>(id: string, op: string, a: Record<string, string> = {}) {
      calls.push(`${id}:${op}`);
      if (op === "get_document") return page(a.path) as T;
      if (op === "save_source") {
        if (refuse) throw new Error(refuse);
        expect(a.hash).toBe(page(a.path).source_hash);
        sources[a.path] = a.source;
        return page(a.path) as T;
      }
      return (op === "get_folders" ? ["Worldbuilding"] : op === "list_audio" ? [] : null) as T;
    },
    current: async () => ({ project: { id: "ash", vault: vault("ash") }, problem: null }),
    open: async (id) => ({ id, vault: vault(id) }),
    close: async () => {}, pick: async () => [], audio: async () => new ArrayBuffer(0), picture: async () => new ArrayBuffer(0),
  };
  const files = {
    onChange: async () => () => {},
    documents: async () => Object.keys(sources).map((path) => ({ id: path, path, title: page(path).title, class: { standing: "unclassified" } })),
    document: async (v: string, key: string) => ({ ...page(key), vault: v, path: key, hash: page(key).source_hash, html: `<p>${sources[key]}</p>`, class: { standing: "unclassified" }, sections: [], backlinks: [], links: [], findings: [] }) as unknown as DocumentView,
    diagnostics: async () => [], attachments: async () => [], place: async () => {},
    summary: async () => vault("ash"),
  } as unknown as VaultClient;
  return { project, files };
}
const settled = async () => { for (let i = 0; i < 20; i++) { await new Promise((r) => setTimeout(r, 0)); flushSync(); } };
async function started() { const { project, files } = clients(); const s = new Studio(project, files); await s.start(); return s; }

beforeEach(() => { sources = { "Worldbuilding/Salt Gate.md": "Old wall.", "Worldbuilding/Mill.md": "A mill." }; calls = []; refuse = ""; });

describe("the open project", () => {
  it("comes back at the start and tells whoever asked", async () => {
    const { project, files } = clients();
    const s = new Studio(project, files);
    const told: (string | null)[] = [];
    s.onOpened((p) => void told.push(p?.id ?? null));
    await s.start();
    expect(s.current?.name).toBe("ash");
    expect(s.documents.documents).toHaveLength(2);
    await s.select("bay");
    await s.close();
    expect(told).toEqual(["ash", "bay", null]);
    expect(s.documents.vault).toBeNull();
  });
  it("stays open when something in it cannot be saved", async () => {
    const s = await started();
    s.beforeLeaving(() => { throw new Error("the file changed"); });
    expect(await s.select("bay")).toBe(false);
    expect(s.open?.id).toBe("ash");
    expect(s.problem).toBe("the file changed");
  });
  it("works without files, and says so by having no client", async () => {
    const s = new Studio(null, null);
    await s.start();
    expect(s.loaded).toBe(true);
    await expect(s.do("get_folders")).rejects.toThrow("Open a campaign");
  });
});

describe("the page screen", () => {
  const type = (text: string) => { const e = document.querySelector<HTMLTextAreaElement>('[data-testid="source"]')!; e.value = text; e.dispatchEvent(new Event("input", { bubbles: true })); flushSync(); };
  async function opened() {
    const s = await started();
    const view = mount(World, { target: document.body, props: { studio: s } });
    s.wanted = { path: "Worldbuilding/Salt Gate.md", anchor: null };
    await settled();
    document.querySelector<HTMLElement>('[data-testid="view-edit"]')!.click();
    await settled();
    return { s, view };
  }
  it("opens a page something else asked for, and saves it before leaving", async () => {
    const { s, view } = await opened();
    type("New wall.");
    expect(document.querySelector('[data-testid="save-state"]')!.textContent).toBe("Not saved yet");
    await s.saveAll();
    expect(sources["Worldbuilding/Salt Gate.md"]).toBe("New wall.");
    await unmount(view);
  });
  it("keeps the text and the project when the file cannot be saved", async () => {
    const { s, view } = await opened();
    refuse = "The file changed on disk";
    type("Mine.");
    expect(await s.select("bay")).toBe(false);
    flushSync();
    expect(document.querySelector<HTMLTextAreaElement>('[data-testid="source"]')!.value).toBe("Mine.");
    expect(document.querySelector('[role="alert"]')!.textContent).toContain("The file changed on disk");
    refuse = "";
    await unmount(view);
  });
});

describe("the story plan", () => {
  it("is read once, not over and over", async () => {
    const s = await started();
    const view = mount(Outline, { target: document.body, props: { studio: s } });
    await settled();
    expect(calls.filter((c) => c === "ash:get_outline")).toHaveLength(1);
    expect(document.querySelector('[data-testid="start-outline"]')).not.toBeNull();
    await unmount(view);
  });
});
