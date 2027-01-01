/** The vault service as the interface sees it. The types mirror `crates/codex-vault` and `src-tauri/src/vaults.rs`. */
import { invoke, isTauri } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";

export type Standing = "rules" | "game" | "reference" | "supporting" | "unclassified" | "proposed" | "superseded" | "archived";
export type Severity = "info" | "warning" | "error";

export interface Classification {
  standing: Standing;
  /** Approval status. Unclassified when nothing records one. */
  status: string;
  /** The library's own word when it is not one of the standard statuses, such as Mixed. */
  recorded?: string | null;
  audience?: string | null;
  module?: string | null;
  basis: string;
  note?: string | null;
}
export interface Diagnostic { code: string; severity: Severity; message: string; where?: string; line?: number }
export interface LibraryModule { id: string; title: string; description?: string; path?: string; anchor?: string }
export interface LibraryProfile { id: string; title: string; status: "playable" | "historical"; capabilities: string[]; modules: Record<string, "required" | "optional" | "unavailable">; limitations: string[] }
export interface VaultError { code: string; message: string; path?: string }
export interface Summary {
  id: string;
  path: string;
  title: string;
  library: { id: string; title: string; game: string; declaredVersion?: string; definedBy: string; foundationVersion?: string; adapter?: string; modules: LibraryModule[]; profiles: LibraryProfile[]; screen?: { title: string; path: string; anchor: string }[] } | null;
  access: "read-only" | "read-write";
  accessNote?: string;
  available: boolean;
  watching: boolean;
  documents: number;
  attachments: number;
  standings: Partial<Record<Standing, number>>;
  problems: Partial<Record<Severity, number>>;
  digest: string;
  revision?: string;
}
export interface DocumentItem { id: string; path: string; title: string; class: Classification; tags?: string[]; /** "type" or "type/subtype" of a campaign page. */ kind?: string }
/** A table of the vault, with where it is and how it stands. */
/** A sheet for printing: a finished page of the library (`page`), or a document or section written as a form. */
export interface Form { group: string; note: string; title: string; path: string; anchor: string; page: boolean }
export interface FoundTable { path: string; document: string; anchor: string; section: string; line: number; headers: string[]; rows: string[][]; class: Classification }
/** One table in a list, without its text. `nth` is its place among the tables of the rendered page. `roll` is there only when the table says how it is rolled. */
export interface TableItem { path: string; document: string; anchor: string; section: string; trail: string[]; nth: number; line: number; headers: string[]; rows: number; roll?: { count: number; sides: number; rows: [number, number][] }; class: Classification }
export interface SectionItem { id: string; anchor: string; title: string; level: number; line: number; class: Classification }
export interface Backlink { id: string; path: string; title: string; anchor: string; section: string; line: number; toAnchor?: string; class: Classification }
export interface DocumentView {
  vault: string;
  id: string;
  idDeclared: boolean;
  path: string;
  title: string;
  hash: string;
  /** Cleaned by the vault service. Links carry data attributes and no addresses. */
  html: string;
  class: Classification;
  sections: SectionItem[];
  backlinks: Backlink[];
  diagnostics: Diagnostic[];
}
export interface Hit { id: string; path: string; title: string; anchor: string; trail: string[]; line: number; snippet: { text: string; hit: boolean }[]; class: Classification }
export interface Results { hits: Hit[]; total: number; leftOut: Partial<Record<Standing, number>>; modulesOff: Record<string, number>; corrected: [string, string][] }
/** Files that are not documents and hold the words: web pages, PDF files, plain text. */
export interface FileHit { path: string; title: string; snippet: { text: string; hit: boolean }[] }
export interface FileResults { hits: FileHit[]; total: number; silent: string[] }
export interface Query { text: string; standings?: Standing[]; audiences?: string[]; folder?: string; modules?: string[]; limit?: number }
export interface Changes { vault: string; added: string[]; changed: string[]; removed: string[]; moved: [string, string][]; available?: boolean }
export interface KnownVault { id: string; path: string; title: string; access: string }
export interface Place { document: string; anchor?: string | null }
export interface Workspace { vaults: KnownVault[]; selected: string | null; places: Record<string, Place> }
export interface Restored { workspace: Workspace; vault: Summary | null; problem: VaultError | null; notes: Diagnostic[] }

export interface VaultClient {
  restore(): Promise<Restored>;
  /** The system's folder dialog. Null when cancelled. */
  choose(): Promise<Summary | null>;
  open(path: string): Promise<Summary>;
  close(vault: string): Promise<void>;
  forget(vault: string): Promise<void>;
  summary(vault: string): Promise<Summary>;
  refresh(vault: string, rebuild: boolean): Promise<Changes>;
  documents(vault: string): Promise<DocumentItem[]>;
  /** The sheets for printing, in the library's order. */
  forms(vault: string): Promise<Form[]>;
  /** One finished sheet as a page that needs no other file. */
  formPage(vault: string, path: string): Promise<string>;
  /** Rule tables, found by the headings of their first columns. */
  tables(vault: string, headers: string[][]): Promise<FoundTable[]>;
  /** Every table in force, without its text. */
  tableList(vault: string): Promise<TableItem[]>;
  /** Files that are not documents: pictures, sounds and the rest. */
  attachments(vault: string): Promise<{ path: string; bytes: number }[]>;
  document(vault: string, key: string): Promise<DocumentView>;
  search(vault: string, query: Query): Promise<Results>;
  searchFiles(vault: string, text: string, limit: number, everything: boolean): Promise<FileResults>;
  diagnostics(vault: string): Promise<Diagnostic[]>;
  remember(vault: string, place: Place): Promise<void>;
  picture(vault: string, path: string): Promise<ArrayBuffer>;
  /** "opened" in another program, or "shown" in its folder when opening it could run something. */
  openFile(vault: string, path: string): Promise<"opened" | "shown">;
  openAddress(address: string): Promise<void>;
  onChange(f: (c: Changes) => void): Promise<() => void>;
}

/** Null outside the desktop application, where there is no file access. */
export function desktopClient(): VaultClient | null {
  if (!isTauri()) return null;
  return {
    restore: () => invoke("vault_restore"),
    choose: () => invoke("vault_choose"),
    open: (path) => invoke("vault_open", { path }),
    close: (vault) => invoke("vault_close", { vault }),
    forget: (vault) => invoke("vault_forget", { vault }),
    summary: (vault) => invoke("vault_summary", { vault }),
    refresh: (vault, rebuild) => invoke("vault_refresh", { vault, rebuild }),
    documents: (vault) => invoke("vault_documents", { vault }),
    forms: (vault) => invoke("vault_forms", { vault }),
    formPage: (vault, path) => invoke("vault_form_page", { vault, path }),
    tables: (vault, headers) => invoke("vault_tables", { vault, headers }),
    tableList: (vault) => invoke("vault_table_list", { vault }),
    attachments: (vault) => invoke("vault_attachments", { vault }),
    document: (vault, key) => invoke("vault_document", { vault, key }),
    search: (vault, query) => invoke("vault_search", { vault, query }),
    searchFiles: (vault, text, limit, everything) => invoke("vault_search_files", { vault, text, limit, everything }),
    diagnostics: (vault) => invoke("vault_diagnostics", { vault }),
    remember: (vault, place) => invoke("vault_place", { vault, place }),
    picture: (vault, path) => invoke("vault_picture", { vault, path }),
    openFile: (vault, path) => invoke("vault_open_file", { vault, path }),
    openAddress: (address) => invoke("open_address", { address }),
    onChange: (f) => listen<Changes>("vault-changed", (e) => f(e.payload)),
  };
}

export function asError(e: unknown): VaultError {
  if (e && typeof e === "object" && "message" in e) return { code: "app.internal", ...(e as object), message: String((e as { message: unknown }).message) };
  return { code: "app.internal", message: String(e) };
}
