import { cleanup, fireEvent, render, screen, waitFor } from "@testing-library/svelte";
import { afterEach, beforeAll, describe, expect, it, vi, type Mock } from "vitest";
import type { Changes, Classification, DocumentView, Query, Restored, Results, Standing, Summary, VaultClient } from "./client";
import { Library } from "./library.svelte";
import LibraryView from "./LibraryView.svelte";
import { buildTree, foldersOf } from "./tree";

beforeAll(() => {
  Element.prototype.scrollIntoView = vi.fn();
  if (!globalThis.CSS?.escape) vi.stubGlobal("CSS", { escape: (s: string) => s });
});
afterEach(cleanup);

const cls = (standing: Standing, status = "Unclassified"): Classification => ({ standing, status, basis: "test" });
const FILES: Record<string, { title: string; class: Classification; html: string }> = {
  "README.md": { title: "Home", class: cls("reference"), html: '<h1 id="sec-home">Home</h1><p><a class="cx-link" data-doc="Rules/Cover.md" data-anchor="half" tabindex="0">to cover</a> <a class="cx-link" data-external="https://example.com">web</a> <a class="cx-link" data-attachment="a.exe">prog</a> <a class="cx-link" data-choices="Rules/Cover.md&#10;Old/Cover.md">two</a></p>' },
  "Rules/Cover.md": { title: "Cover", class: cls("rules", "Approved"), html: '<h1 id="sec-cover">Cover</h1><h2 id="sec-half">Half</h2>' },
  "Old/Cover.md": { title: "Old cover", class: cls("archived"), html: "<h1>Old</h1>" },
};
const summary = (over: Partial<Summary> = {}): Summary => ({ id: "v1", path: "/vault", title: "Test vault", library: null, access: "read-only", available: true, watching: true, documents: 3, attachments: 0, standings: { rules: 1 }, problems: {}, digest: "d", ...over });
const nothing: Restored = { workspace: { vaults: [], selected: null, places: {} }, vault: null, problem: null, notes: [] };

function fake(over: Partial<VaultClient> = {}) {
  let tell: (c: Changes) => void = () => {};
  const files = structuredClone(FILES);
  const client = {
    restore: vi.fn(async () => nothing),
    choose: vi.fn(async () => summary()),
    open: vi.fn(async (_: string) => summary()),
    close: vi.fn(async () => {}),
    forget: vi.fn(async () => {}),
    summary: vi.fn(async () => summary()),
    refresh: vi.fn(async () => ({ vault: "v1", added: [], changed: [], removed: [], moved: [] })),
    documents: vi.fn(async () => Object.entries(files).map(([path, f]) => ({ id: path, path, title: f.title, class: f.class }))),
    document: vi.fn(async (_: string, key: string): Promise<DocumentView> => {
      const f = files[key];
      if (!f) throw { code: "document.not-found", message: "That document is not in the vault." };
      return { vault: "v1", id: key, idDeclared: false, path: key, title: f.title, hash: f.html, html: f.html, class: f.class, sections: [], backlinks: [], diagnostics: [] };
    }),
    search: vi.fn(async (_: string, q: Query): Promise<Results> => ({
      hits: [{ id: "Rules/Cover.md", path: "Rules/Cover.md", title: "Cover", anchor: "half", trail: ["Half"], line: 3, snippet: [{ text: "half ", hit: false }, { text: q.text, hit: true }], class: cls("rules", "Approved") }],
      total: 1, leftOut: q.standings ? {} : { archived: 2 }, modulesOff: {}, corrected: [],
    })),
    diagnostics: vi.fn(async () => []),
    remember: vi.fn(async () => {}),
    picture: vi.fn(async () => new ArrayBuffer(0)),
    openFile: vi.fn(async () => "shown" as const),
    openAddress: vi.fn(async () => {}),
    onChange: vi.fn(async (f: (c: Changes) => void) => { tell = f; return () => {}; }),
    ...over,
  } as { [K in keyof VaultClient]: Mock<VaultClient[K]> };
  return { client, files, tell: (c: Partial<Changes>) => tell({ vault: "v1", added: [], changed: [], removed: [], moved: [], ...c }) };
}
async function opened(over: Partial<VaultClient> = {}) {
  const f = fake(over);
  const library = new Library(f.client);
  await library.start();
  await library.open("/vault");
  render(LibraryView, { library });
  return { ...f, library };
}

describe("the Library", () => {
  it("restores the vault, document and heading of the last run", async () => {
    const { client } = fake({ restore: vi.fn(async () => ({ ...nothing, workspace: { vaults: [], selected: "v1", places: { v1: { document: "Rules/Cover.md", anchor: "half" } } }, vault: summary() })) });
    const library = new Library(client);
    render(LibraryView, { library });
    expect((await screen.findByTestId("library-document")).dataset.path).toBe("Rules/Cover.md");
    expect(library.target.anchor).toBe("half");
    expect(client.restore).toHaveBeenCalledTimes(1);
    await library.start();
    expect(client.restore).toHaveBeenCalledTimes(1);
  });

  it("says why the last vault could not be opened and offers it again", async () => {
    const { client } = fake({ restore: vi.fn(async () => ({ ...nothing, workspace: { vaults: [{ id: "v1", path: "E:\\rules", title: "Rules", access: "read-only" }], selected: "v1", places: {} }, problem: { code: "vault.not-found", message: "Its drive is not connected.", path: "E:\\rules" } })) });
    render(LibraryView, { library: new Library(client) });
    expect((await screen.findByTestId("library-problem")).textContent).toContain("Its drive is not connected.");
    await fireEvent.click(screen.getByText("Rules"));
    expect(client.open).toHaveBeenCalledWith("E:\\rules");
    expect(await screen.findByTestId("library-document")).toBeTruthy();
  });

  it("works without the desktop shell, and says so", () => {
    render(LibraryView, { library: new Library(null) });
    expect(screen.getByText(/needs the installed Codex/)).toBeTruthy();
  });

  it("leaves archived documents out of the list until asked, and marks them", async () => {
    await opened();
    expect(screen.queryByText("Old")).toBeNull();
    await fireEvent.click(screen.getByTestId("library-everything"));
    await fireEvent.click(screen.getByText("Old"));
    await fireEvent.click(screen.getByText("Old cover"));
    await waitFor(() => expect(screen.getByTestId("library-banner").textContent).toMatch(/Archived\. .*not in force/));
  });

  it("follows links, goes back, and never leaves the page", async () => {
    const { client, library } = await opened();
    await fireEvent.click(screen.getByText("to cover"));
    await waitFor(() => expect(library.document?.path).toBe("Rules/Cover.md"));
    expect(library.target.anchor).toBe("half");
    expect(client.remember).toHaveBeenLastCalledWith("v1", { document: "Rules/Cover.md", anchor: "half" });
    await fireEvent.click(screen.getByTestId("library-back"));
    await waitFor(() => expect(library.document?.path).toBe("README.md"));
    expect(library.canGoForward).toBe(true);
    await fireEvent.click(screen.getByText("web"));
    expect(client.openAddress).not.toHaveBeenCalled();
    await fireEvent.click(screen.getByText("Open", { selector: ".message button" }));
    expect(client.openAddress).toHaveBeenCalledWith("https://example.com");
    await fireEvent.click(screen.getByText("prog"));
    await waitFor(() => expect(screen.getByTestId("library-message").textContent).toContain("does not start this kind of file"));
    await fireEvent.click(screen.getByText("two"));
    expect(screen.getByTestId("library-message").textContent).toContain("Old/Cover.md");
  });

  it("searches, says what was left out, and opens a result at its heading", async () => {
    const { client, library } = await opened();
    await fireEvent.input(screen.getByTestId("library-search"), { target: { value: "cover" } });
    await fireEvent.click(await screen.findByTestId("library-hit"));
    await waitFor(() => expect(library.target.anchor).toBe("half"));
    await fireEvent.click(screen.getByTestId("library-left-out"));
    await waitFor(() => expect(screen.queryByTestId("library-left-out")).toBeNull());
    expect(client.search.mock.lastCall![1].standings).toContain("archived");
  });

  it("shows only the newest answer when answers arrive out of order", async () => {
    const wait: ((r: Results) => void)[] = [];
    const { library } = await opened({ search: vi.fn(() => new Promise<Results>((r) => wait.push(r))) });
    const answer = (total: number): Results => ({ hits: [], total, leftOut: {}, modulesOff: {}, corrected: [] });
    const a = library.search("a"), b = library.search("ab");
    wait[1](answer(2)); await b;
    wait[0](answer(1)); await a;
    expect(library.results?.total).toBe(2);
    expect(library.searching).toBe(false);
  });

  it("takes in changes on disk without losing the reader's place", async () => {
    const { files, tell, library } = await opened();
    await library.go("Rules/Cover.md", "half");
    files["Rules/Cover.md"].html = "<h1>Cover, revised</h1>";
    tell({ changed: ["Rules/Cover.md"] });
    expect(await screen.findByText("Cover, revised")).toBeTruthy();
    files["Rules/New.md"] = files["Rules/Cover.md"];
    delete files["Rules/Cover.md"];
    tell({ moved: [["Rules/Cover.md", "Rules/New.md"]] });
    await waitFor(() => expect(library.document?.path).toBe("Rules/New.md"));
    delete files["Rules/New.md"];
    tell({ removed: ["Rules/New.md"] });
    await waitFor(() => expect(library.message).toContain("deleted or renamed"));
    expect(library.document?.path).toBe("Rules/New.md");
    tell({ vault: "other", removed: ["README.md"] });
    expect(library.documents).toHaveLength(2);
  });

  it("reports a failed open and keeps the vault that was open", async () => {
    const { client, library } = await opened();
    client.open.mockRejectedValueOnce({ code: "vault.not-found", message: "No such folder." });
    await library.open("/nope");
    expect([library.phase, library.problem?.message]).toEqual(["open", "No such folder."]);
    await library.go("Nope.md");
    expect(library.message).toContain("not in the vault");
    expect(library.document?.path).toBe("README.md");
    client.choose.mockResolvedValueOnce(null);
    await library.choose();
    expect(library.phase).toBe("open");
  });
});

it("builds the tree with counts, README first and numbers in order", () => {
  const t = buildTree(["B/10.md", "B/9.md", "B/README.md", "A/x/y.md", "z.md"].map((path) => ({ id: path, path, title: path.split("/").pop()!, class: cls("rules") })));
  expect([t.count, t.folders.map((f) => [f.name, f.count])]).toEqual([5, [["A", 1], ["B", 3]]]);
  expect(t.folders[1].documents.map((d) => d.title)).toEqual(["README.md", "9.md", "10.md"]);
  expect(foldersOf("A/x/y.md")).toEqual(["A", "A/x"]);
});
