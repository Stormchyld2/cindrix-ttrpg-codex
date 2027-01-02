/** The open project's manuscript: its chapters and scenes, the one being written, and saving it. */
import { message } from "./client";
import type { Studio } from "./studio.svelte";

export interface Chapter { id: string; title: string; position: number; is_part: boolean; synopsis: string | null; locked: boolean }
export interface Scene { id: string; chapter_id: string; title: string; synopsis: string | null; prose: string | null; position: number; scene_type: SceneType; scene_status: SceneStatus }
export type SceneType = "normal" | "notes" | "todo" | "unused";
export type SceneStatus = "draft" | "revised" | "final";
interface Projection { chapters: Chapter[]; scenes_by_chapter: Record<string, Scene[]>; beats_by_scene: Record<string, { id: string; content: string }[]> }
export interface ChapterFile { chapter_id: string; path: string | null; by_scene: boolean; /** The chapter's own document, however its prose is kept. */ document: string | null; not_editable: string[] }
export interface Stats { project_words: number; chapter_words: Record<string, number>; daily_goal: number; today_words: number; session_words: number; streak: number }
/** What is being written: a whole chapter, or one scene of a chapter that keeps a file for each scene. */
export interface Place { chapter: string; scene: string }

const DELAY_MS = 900;
const BREAK = "<hr>";
export const draftKey = (project: string, p: Place) => `cindrix.codex:unsaved-prose:${project}:${p.scene || p.chapter}`;

export class Manuscript {
  data = $state.raw<Projection | null>(null);
  files = $state.raw<ChapterFile[]>([]);
  stats = $state.raw<Stats | null>(null);
  place = $state.raw<Place | null>(null);
  draft = $state("");
  state = $state<"saved" | "waiting" | "saving" | "failed" | "conflict">("saved");
  error = $state("");
  loading = $state(true);
  /** Raised when the editor must show `draft` again because it came from the file. */
  shown = $state(0);
  private base = "";
  private timer: ReturnType<typeof setTimeout> | undefined;
  private queue: Promise<void> = Promise.resolve();
  private readonly project: string;

  readonly chapters = $derived(this.data?.chapters ?? []);
  readonly chapter = $derived(this.chapters.find((c) => c.id === this.place?.chapter) ?? null);
  readonly file = $derived(this.files.find((f) => f.chapter_id === this.place?.chapter) ?? null);
  readonly scene = $derived(this.place?.scene ? (this.scenes(this.place.chapter).find((s) => s.id === this.place!.scene) ?? null) : null);
  readonly locked = $derived((this.file?.not_editable.length ?? 0) > 0 || !!this.chapter?.locked);

  constructor(private readonly studio: Studio) { this.project = studio.open?.id ?? ""; }

  scenes(chapter: string): Scene[] { return this.data?.scenes_by_chapter[chapter] ?? []; }
  words(chapter: string) { return this.stats?.chapter_words[chapter] ?? 0; }
  /** The prose of a place as it is in its file. */
  html(p: Place): string {
    const list = this.scenes(p.chapter);
    if (p.scene) return list.find((s) => s.id === p.scene)?.prose ?? "";
    return list.map((s) => s.prose?.trim() ?? "").filter(Boolean).join(BREAK);
  }
  private get dirty() { return this.draft !== this.base; }

  async load() {
    try {
      const [data, files, stats] = await Promise.all([this.studio.do<Projection>("get_manuscript"), this.studio.do<ChapterFile[]>("get_chapter_files"), this.studio.do<Stats>("get_writing_stats").catch(() => null)]);
      this.take(data); this.files = files; this.stats = stats;
      this.error = "";
    } catch (e) { this.error = message(e); }
    this.loading = false;
  }
  private take(data: Projection) {
    this.data = data;
    const p = this.place;
    if (!p) return;
    // A scene is followed into the chapter it was moved to.
    const at = p.scene ? Object.values(data.scenes_by_chapter).flat().find((s) => s.id === p.scene) : null;
    if (at && at.chapter_id !== p.chapter) this.place = { chapter: at.chapter_id, scene: at.id };
    const gone = p.scene ? !at : !data.chapters.some((c) => c.id === p.chapter);
    if (gone) { this.place = null; this.base = this.draft = ""; return; }
    const now = this.html(this.place!);
    if (this.dirty || this.state === "saving") return; // What is being written wins until it is saved or refused.
    if (now !== this.base) { this.base = this.draft = now; this.shown++; }
  }
  private async counts() { this.stats = await this.studio.do<Stats>("get_writing_stats").catch(() => this.stats); }

  async go(p: Place) {
    if (p.chapter === this.place?.chapter && p.scene === this.place.scene) return;
    await this.settle();
    this.place = p;
    this.base = this.draft = this.html(p);
    this.state = "saved"; this.error = "";
    const left = this.recall(p);
    if (left !== null && left !== this.base) { this.draft = left; this.state = "conflict"; this.error = "There is text here that was not saved the last time."; }
    this.shown++;
  }
  private recall(p: Place) { try { return localStorage.getItem(draftKey(this.project, p)); } catch { return null; } }
  private keepDraft() { try { if (this.place) localStorage.setItem(draftKey(this.project, this.place), this.draft); } catch { /* The file is still written. */ } }
  private dropDraft(p: Place, html: string) { try { if (localStorage.getItem(draftKey(this.project, p)) === html) localStorage.removeItem(draftKey(this.project, p)); } catch { /* Nothing kept. */ } }

  typed(html: string) {
    if (html === this.draft) return;
    this.draft = html;
    this.keepDraft();
    if (this.state === "conflict") return; // The user decides first.
    this.state = "waiting";
    clearTimeout(this.timer);
    this.timer = setTimeout(() => void this.save().catch(() => {}), DELAY_MS);
  }
  /** Save now. Saves run one after another, so an older one never lands on a newer one. */
  save(over = false): Promise<void> {
    clearTimeout(this.timer);
    const run = this.queue.then(() => this.write(over));
    this.queue = run.catch(() => {});
    return run;
  }
  private async write(over: boolean) {
    const p = this.place, html = this.draft;
    if (!p || !this.dirty || this.locked) return;
    this.state = "saving";
    try {
      const args = { html, before: over ? null : this.base };
      const data = await (p.scene ? this.studio.do<Projection>("save_scene", { scene: p.scene, ...args }) : this.studio.do<Projection>("save_chapter", { chapter: p.chapter, ...args }));
      this.data = data;
      // The file may say it a little differently, such as without empty lines at the end. That is what is compared next time.
      const same = this.draft === html;
      this.base = this.html(p);
      this.dropDraft(p, html);
      if (same) { this.draft = this.base; this.state = "saved"; } else { this.state = "waiting"; this.timer = setTimeout(() => void this.save().catch(() => {}), DELAY_MS); }
      this.error = "";
      if (!this.file?.path && !this.file?.by_scene) this.files = await this.studio.do<ChapterFile[]>("get_chapter_files").catch(() => this.files);
      void this.counts();
    } catch (e) {
      this.error = message(e);
      this.state = /another program/.test(this.error) ? "conflict" : "failed";
      throw e;
    }
  }
  /** Save, or say why not, before anything else is shown. */
  async settle() {
    await this.queue;
    if (this.state === "conflict" && this.dirty) throw new Error("Choose which version of the open chapter to keep first.");
    if (this.dirty) await this.save();
  }
  /** After a conflict: keep the text written here. The file's version stays as a dated copy. */
  async keepMine() {
    this.state = "waiting";
    await this.save(true);
  }
  /** After a conflict: show what the file has. */
  async takeTheirs() {
    const p = this.place!;
    const mine = this.draft;
    this.draft = this.base; this.state = "saved"; this.error = "";
    this.dropDraft(p, mine);
    await this.load();
    this.base = this.draft = this.html(p);
    this.shown++;
  }

  private async change(op: string, args: object) {
    await this.settle();
    const data = await this.studio.do<Projection>(op, args);
    this.take(data);
    this.files = await this.studio.do<ChapterFile[]>("get_chapter_files");
    // A chapter that now keeps a file for each scene is written scene by scene.
    const p = this.place;
    if (p && !p.scene && this.file?.by_scene && this.scenes(p.chapter)[0]) await this.go({ chapter: p.chapter, scene: this.scenes(p.chapter)[0]!.id });
    await this.counts();
    return data;
  }
  rename(what: "chapter" | "scene", id: string, title: string) { return this.change(`rename_${what}`, { [what]: id, title }); }
  summarize(id: string, text: string) { return this.change("summarize", { id, text }); }
  place_scene(scene: string, chapter: string, index: number) { return this.change("move_scene", { scene, chapter, index }); }
  /** Give each scene of a one-file chapter a file, so that scenes can be moved and named. */
  separate(chapter: string) { return this.change("separate_scenes", { chapter }); }
  async archiveScene(id: string) {
    const home = this.scenes(this.place?.chapter ?? ""), at = home.findIndex((s) => s.id === id), chapter = this.place?.chapter;
    await this.change("archive_scene", { scene: id });
    if (!this.place && chapter) await this.go({ chapter, scene: (this.scenes(chapter)[at] ?? this.scenes(chapter)[at - 1])?.id ?? "" });
  }
  async addChapter(title: string, synopsis = "") {
    const before = new Set(this.chapters.map((c) => c.id));
    const data = await this.change("create_chapter", { title, synopsis });
    const made = data.chapters.find((c) => !before.has(c.id)) ?? data.chapters.at(-1);
    if (made) await this.go({ chapter: made.id, scene: "" });
  }
  async addScene(chapter: Chapter, title: string, synopsis = "") { await this.change("create_scene", { chapter: chapter.title, title, synopsis }); }
  async move(id: string, by: number) {
    const ids = this.chapters.map((c) => c.id), at = ids.indexOf(id), to = at + by;
    if (to < 0 || to >= ids.length) return;
    ids.splice(to, 0, ...ids.splice(at, 1));
    await this.change("reorder_chapters", { chapters: ids });
  }
  async describe(scene: string, details: { scene_type?: SceneType; scene_status?: SceneStatus }) {
    await this.studio.do("save_scene_details", { scene, details });
    await this.load();
  }
  /** The file that holds what is being written. */
  readonly source = $derived(this.place?.scene ? `Manuscript/Scenes/${this.place.scene}.md` : (this.file?.path ?? null));
  /** After an earlier version was brought back. */
  async reread() { const p = this.place; await this.load(); if (p && this.place) { this.base = this.draft = this.html(p); this.state = "saved"; this.error = ""; this.shown++; } }
  async duplicate() {
    const path = this.file?.document;
    if (!path) throw new Error("This chapter is only planned. It has no text to copy.");
    await this.settle();
    await this.studio.do("duplicate_document", { path });
    await this.load();
  }
  async archive() {
    const path = this.file?.document;
    if (!path) throw new Error("This chapter is only planned. Remove it in the outline or the planning document.");
    await this.settle();
    const d = await this.studio.do<{ source_hash: string }>("get_document", { path });
    const at = this.chapters.findIndex((c) => c.id === this.place?.chapter);
    await this.studio.do("archive_document", { path, hash: d.source_hash });
    this.place = null; this.base = this.draft = ""; this.state = "saved";
    await this.load();
    const next = this.chapters[at] ?? this.chapters[at - 1];
    if (next) await this.go({ chapter: next.id, scene: this.files.find((f) => f.chapter_id === next.id)?.by_scene ? (this.scenes(next.id)[0]?.id ?? "") : "" });
  }
  /** Note something on the open chapter's own page: that it is locked, or that it only opens a part of the book. */
  async mark(key: "locked" | "part", on: boolean) {
    const path = this.file?.document;
    if (!path) throw new Error("This chapter is only planned. Write something in it first.");
    await this.settle();
    const d = await this.studio.do<{ source_hash: string }>("get_document", { path });
    await this.studio.do("save_field", { path, key, value: on, hash: d.source_hash });
    await this.load();
  }
  async setGoal(words: number) { await this.studio.do("save_writing_goal", { words }); await this.counts(); }
  async newSession() { await this.studio.do("reset_writing_session"); await this.counts(); }
}
