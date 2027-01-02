<script lang="ts" module>
  import type { Place } from "./manuscript.svelte";
  const key = (project: string) => `cindrix.codex:writing-place:${project}`;
  /** Where the writer was in each project, also after the program was closed. */
  const places = {
    get(project: string): Place | null { try { const p = JSON.parse(localStorage.getItem(key(project)) ?? "null"); return typeof p?.chapter === "string" && typeof p.scene === "string" ? p : null; } catch { return null; } },
    set(project: string, p: Place) { try { localStorage.setItem(key(project), JSON.stringify(p)); } catch { /* It opens at the first chapter. */ } },
  };
</script>

<script lang="ts">
  /** Long-form writing: the manuscript's chapters, the page, and what was planned for it. */
  import { Modal } from "@blackbox/shared-ui";
  import { Archive, ArrowDown, ArrowUp, ChevronLeft, Copy, Download, FilePlus2, History, Maximize2, Minimize2, Plus, Search, Settings, Share, Users } from "lucide-svelte";
  import { onDestroy, tick, untrack } from "svelte";
  import { message } from "./client";
  import Comments from "./Comments.svelte";
  import ExportDialog from "./ExportDialog.svelte";
  import ImportManuscript from "./ImportManuscript.svelte";
  import { type Chapter, Manuscript } from "./manuscript.svelte";
  import ManuscriptSettings, { type ProjectSettings } from "./ManuscriptSettings.svelte";
  import References from "./References.svelte";
  import RecoveryDialog from "./RecoveryDialog.svelte";
  import ReviewDialog from "./ReviewDialog.svelte";
  import SceneCard from "./SceneCard.svelte";
  import VersionsDialog from "./VersionsDialog.svelte";
  import ProseEditor, { type ProseHandle } from "./ProseEditor.svelte";
  import { countWords, findInText, type Hit, textOf } from "./proseSearch";
  import type { Studio } from "./studio.svelte";
  import "./studio.css";

  let { studio, print, onPage }: { studio: Studio; /** Show a world page on its own screen. */ onPage?: (path: string) => void; print?: (title: string, html: string) => void } = $props();
  const m = untrack(() => new Manuscript(studio));
  const project = untrack(() => studio.open?.id ?? "");
  let handle = $state<ProseHandle>();
  let focus = $state(false);
  let problem = $state("");
  let dialog = $state<"" | "chapter" | "scene" | "export" | "versions" | "back" | "reviews" | "import" | "settings">("");
  let beside = $state<"plan" | "comments" | "references">("plan");
  let form = $state({ title: "", synopsis: "" });
  let finding = $state(false);
  let find = $state({ text: "", with: "", exact: false, count: 0 });
  let goal = $state("");
  let about = $state.raw<ProjectSettings | null>(null);
  void untrack(() => studio.do<ProjectSettings>("get_project_settings")).then((s) => (about = s), () => {});
  /** About 250 words to a page, as Catalyst counted. */
  const pages = $derived(Math.max(1, Math.round((m.stats?.project_words ?? 0) / 250)));
  const before = $derived.by(() => {
    const all = m.chapters.flatMap((c) => m.scenes(c.id).map((s) => ({ chapter: c, scene: s })));
    const at = all.findIndex((x) => (place?.scene ? x.scene.id === place.scene : x.chapter.id === place?.chapter));
    const p = all[at - 1];
    const text = p && (p.scene.synopsis || (p.chapter.id !== place?.chapter && p.chapter.synopsis));
    return text ? { title: p.scene.title, text } : null;
  });
  const place = $derived(m.place);
  const list = $derived(m.scenes(place?.chapter ?? ""));
  const words = $derived(countWords(m.draft));
  const STATE = { saved: "Saved", waiting: "Not saved yet", saving: "Saving…", failed: "Not saved", conflict: "Two versions" } as const;
  const hits = $derived<Hit[]>(finding && find.text.trim().length > 1 ? m.chapters.flatMap((c) => findInText(textOf(place?.chapter === c.id && !place.scene ? m.draft : m.html({ chapter: c.id, scene: "" })), find.text, { chapter: c.id, scene: "" }, 8)).slice(0, 60) : []);
  const run = async (f: () => Promise<unknown>) => { problem = ""; try { await f(); return true; } catch (e) { problem = message(e); return false; } };

  void m.load().then(async () => {
    const was = places.get(project), first = m.chapters.find((c) => !c.is_part);
    const there = was && m.chapters.find((c) => c.id === was.chapter);
    const at = there ? (was!.scene && m.scenes(there.id).some((s) => s.id === was!.scene) ? was! : choice(there)) : first && choice(first);
    if (at) await run(() => m.go(at));
  });
  /** A chapter that keeps a file for each scene is written scene by scene. */
  const choice = (c: Chapter): Place => ({ chapter: c.id, scene: m.files.find((f) => f.chapter_id === c.id)?.by_scene ? (m.scenes(c.id)[0]?.id ?? "") : "" });
  const open = (p: Place) => run(() => m.go(p));
  $effect(() => { if (m.place) places.set(project, m.place); });
  // Another program, or another screen, changed the files.
  let first = true;
  $effect(() => { void studio.documents.documents; untrack(() => { if (first) first = false; else if (m.state === "saved") void m.load(); }); });
  const off = untrack(() => studio.beforeLeaving(() => m.settle()));
  onDestroy(() => { off(); void m.settle().catch(() => {}); });

  function search() { everywhere = ""; find.count = handle?.find(find.text, find.exact) ?? 0; }
  let everywhere = $state("");
  /** Replace in every chapter, one after another as if by hand, after keeping a snapshot of the whole project. */
  async function replaceAll() {
    const { text, with: other, exact } = find, was = place;
    everywhere = "Keeping a snapshot…";
    let n = 0;
    const left: string[] = [];
    await run(async () => {
      await m.settle();
      await studio.do("make_snapshot", { name: `Before replacing ${text.trim()}`.slice(0, 60) });
      for (const c of m.chapters) {
        const by = m.files.find((f) => f.chapter_id === c.id)?.by_scene;
        for (const p of by ? m.scenes(c.id).map((s) => ({ chapter: c.id, scene: s.id })) : [{ chapter: c.id, scene: "" }]) {
          if (!textOf(m.html(p)).toLocaleLowerCase().includes(text.toLocaleLowerCase())) continue;
          everywhere = `Replacing in ${c.title}…`;
          await m.go(p); await tick(); await tick();
          if (m.locked) { left.push(c.title); continue; }
          if (handle?.find(text, exact)) { n += handle.replaceAll(other); await m.settle(); }
        }
      }
      if (was) await m.go(was);
    });
    everywhere = `${n} replaced.${left.length ? ` Locked, so left as it was: ${[...new Set(left)].join(", ")}.` : ""} The snapshot from before is under Archive and snapshots.`;
  }
  function closeFind() { finding = false; handle?.find("", false); }
  async function jump(h: Hit) { if (await open({ chapter: h.chapter, scene: h.scene })) { await tick(); search(); } }
  function keys(e: KeyboardEvent) {
    if ((e.ctrlKey || e.metaKey) && !e.shiftKey && e.key.toLowerCase() === "f" && place) { e.preventDefault(); e.stopPropagation(); finding = true; }
    else if (e.key === "Escape" && !dialog && (finding || focus)) { e.preventDefault(); if (finding) closeFind(); else focus = false; }
  }
  async function make() {
    const { title, synopsis } = form;
    if (await run(() => (dialog === "chapter" ? m.addChapter(title.trim(), synopsis.trim()) : m.addScene(m.chapter!, title.trim(), synopsis.trim())))) dialog = "";
  }
</script>

<!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
<section class="st writing" class:focus data-testid="writing" aria-label="Writing" onkeydown={keys}>
  {#if !focus}
    <aside class="chapters" aria-label="Chapters">
      <div class="row head"><h2>{studio.current?.name}</h2><button type="button" class="btn icon push" title="About this manuscript" aria-label="About this manuscript" data-testid="manuscript-about" onclick={() => (dialog = "settings")}><Settings size={15} aria-hidden="true" /></button><button type="button" class="btn icon" title="New chapter" aria-label="New chapter" data-testid="new-chapter" onclick={() => { form = { title: "", synopsis: "" }; dialog = "chapter"; }}><FilePlus2 size={15} aria-hidden="true" /></button></div>
      <ol class="scroll">
        {#each m.chapters as c, i (c.id)}
          <li class:part={c.is_part}>
            <div class="chapter" class:on={place?.chapter === c.id}>
              <button type="button" class="name" data-testid="chapter" aria-current={place?.chapter === c.id ? "true" : undefined} onclick={() => open(choice(c))}><span>{c.title}</span><small>{m.words(c.id).toLocaleString()} words</small></button>
              {#if place?.chapter === c.id}<span class="moves"><button type="button" aria-label="Move {c.title} up" disabled={i === 0} onclick={() => run(() => m.move(c.id, -1))}><ArrowUp size={13} aria-hidden="true" /></button><button type="button" aria-label="Move {c.title} down" disabled={i === m.chapters.length - 1} onclick={() => run(() => m.move(c.id, 1))}><ArrowDown size={13} aria-hidden="true" /></button></span>{/if}
            </div>
            {#if place?.chapter === c.id && m.file?.by_scene}<ol>{#each m.scenes(c.id) as s (s.id)}<li><button type="button" class="scene" aria-current={place.scene === s.id ? "true" : undefined} onclick={() => open({ chapter: c.id, scene: s.id })}>{s.title}</button></li>{/each}</ol>{/if}
          </li>
        {:else}{#if !m.loading}<li class="pad muted">No chapters yet. Each chapter becomes a Markdown file in the Manuscript folder.</li>{/if}{/each}
      </ol>
      <div class="row pad-s"><button type="button" class="btn" data-testid="writing-back" onclick={() => (dialog = "back")}><History size={14} aria-hidden="true" /> Archive and snapshots</button><button type="button" class="btn" data-testid="writing-import" onclick={() => (dialog = "import")}><Download size={14} aria-hidden="true" /> Bring in a manuscript</button></div>
      {#if m.stats}
        {@const st = m.stats}
        <div class="stats">
          <div><strong>{st.project_words.toLocaleString()}</strong> {about?.word_target ? `of ${about.word_target.toLocaleString()} words` : "words in all"}{#if studio.current?.project_type === "screenplay"} · about {pages}{about?.target_page_count ? ` of ${about.target_page_count}` : ""} pages{/if}</div>
          <div><strong>{st.today_words.toLocaleString()}</strong> today{#if st.daily_goal}{" "}of {st.daily_goal.toLocaleString()}{/if}{#if st.streak > 1} · {st.streak} days in a row{/if}</div>
          {#if st.daily_goal}<progress max={st.daily_goal} value={Math.min(st.today_words, st.daily_goal)} aria-label="Today's goal"></progress>{/if}
          <form class="row" onsubmit={(e) => { e.preventDefault(); void run(() => m.setGoal(Math.max(0, Math.round(+goal) || 0))).then(() => (goal = "")); }}><input inputmode="numeric" bind:value={goal} aria-label="Daily goal in words" placeholder="Daily goal: {st.daily_goal || "none"}" /><button class="btn" disabled={!goal.trim()}>Set</button></form>
          <div>{st.session_words.toLocaleString()} this session <button type="button" class="link" onclick={() => run(() => m.newSession())}>Start again</button></div>
        </div>
      {/if}
    </aside>
  {/if}

  <div class="desk">
    {#if problem || m.error}
      <div class="alert row" role="alert"><span>{m.error || problem}</span>
        {#if m.state === "conflict"}<span class="row push"><button type="button" class="btn" data-testid="keep-mine" onclick={() => run(() => m.keepMine())}>Keep the text here</button><button type="button" class="btn" data-testid="take-theirs" onclick={() => run(() => m.takeTheirs())}>Use the file's text</button></span>
        {:else if m.state === "failed"}<button type="button" class="btn push" onclick={() => run(() => m.save())}>Try again</button>{/if}</div>
    {/if}
    {#if place && m.chapter}
      <header class="row title">
        {#if focus}<button type="button" class="btn icon" aria-label="Show the chapters" onclick={() => (focus = false)}><ChevronLeft size={15} aria-hidden="true" /></button>{/if}
        <h2>{m.chapter.title}{#if m.scene}{" "}<small>{m.scene.title}</small>{/if}</h2>
        <small data-testid="prose-words">{words.toLocaleString()} words</small><small data-testid="prose-state">{STATE[m.state]}</small>
        <span class="row push">
          <button type="button" class="btn icon" title="Find and replace" aria-label="Find and replace" aria-pressed={finding} data-testid="prose-find" onclick={() => (finding ? closeFind() : (finding = true))}><Search size={15} aria-hidden="true" /></button>
          <button type="button" class="btn icon" title="Earlier versions" aria-label="Earlier versions" data-testid="prose-versions" disabled={!m.source} onclick={() => run(async () => { await m.settle(); dialog = "versions"; })}><History size={15} aria-hidden="true" /></button>
          <button type="button" class="btn icon" title="Copy this chapter" aria-label="Copy this chapter" data-testid="chapter-copy" onclick={() => run(() => m.duplicate())}><Copy size={15} aria-hidden="true" /></button>
          <button type="button" class="btn icon" title="Archive this chapter" aria-label="Archive this chapter" data-testid="chapter-archive" onclick={() => run(() => m.archive())}><Archive size={15} aria-hidden="true" /></button>
          <button type="button" class="btn icon" title="Readers and editors" aria-label="Readers and editors" data-testid="prose-reviews" onclick={() => (dialog = "reviews")}><Users size={15} aria-hidden="true" /></button>
          <button type="button" class="btn icon" title="Export or print" aria-label="Export or print the manuscript" data-testid="prose-export" onclick={() => (dialog = "export")}><Share size={15} aria-hidden="true" /></button>
          <button type="button" class="btn icon" title={focus ? "Leave focus" : "Only the page"} aria-label="Only the page" aria-pressed={focus} data-testid="prose-focus" onclick={() => (focus = !focus)}>{#if focus}<Minimize2 size={15} aria-hidden="true" />{:else}<Maximize2 size={15} aria-hidden="true" />{/if}</button>
        </span>
      </header>
      {#if m.chapter.locked}<p class="note" data-testid="locked">This chapter is locked. <button type="button" class="link" onclick={() => run(() => m.mark("locked", false))}>Unlock it</button> to change it.</p>
      {:else if m.locked}<p class="note">This chapter has {m.file!.not_editable.join(" and ")}, which this view would lose, so it can only be read here. Edit it as a page in the World Builder.</p>{/if}
      {#if finding}
        <form class="row findbar" onsubmit={(e) => { e.preventDefault(); handle?.step(1); }}>
          <input data-autofocus bind:value={find.text} oninput={search} aria-label="Find" placeholder="Find" data-testid="find-text" /><input bind:value={find.with} aria-label="Replace with" placeholder="Replace with" />
          <label class="row"><input type="checkbox" bind:checked={find.exact} onchange={search} /> Same capitals</label><small data-testid="find-count">{find.count} here</small>
          <button class="btn" disabled={!find.count}>Next</button><button type="button" class="btn" disabled={!find.count} onclick={() => handle?.step(-1)}>Back</button>
          {#if !m.locked}<button type="button" class="btn" disabled={!find.count} onclick={() => { handle?.replace(find.with); search(); }}>Replace</button><button type="button" class="btn" disabled={!find.count} onclick={() => { handle?.replaceAll(find.with); search(); }}>Replace all here</button>{/if}
        </form>
      {/if}
      {#key `${place.chapter}:${place.scene}`}<ProseEditor html={m.draft} shown={m.shown} readonly={m.locked} screenplay={studio.current?.project_type === "screenplay"} label={m.scene?.title ?? m.chapter.title} onChange={(h) => m.typed(h)} onSave={() => void run(() => m.save())} bind:handle />{/key}
    {:else if !m.loading}<div class="pad stack"><h2 class="big">Writing</h2><p class="muted">Make a chapter to start. The text is saved as ordinary Markdown while you write.</p><button type="button" class="btn primary" onclick={() => { form = { title: "", synopsis: "" }; dialog = "chapter"; }}><Plus size={15} aria-hidden="true" /> New chapter</button></div>{/if}
  </div>

  {#if !focus && place && m.chapter}
    <aside class="plan scroll" aria-label={finding && find.text ? "Found in the manuscript" : "Beside the text"}>
      <div class="row beside" role="group" aria-label="Beside the text">{#each [["plan", "Plan"], ["comments", "Comments"], ["references", "World"]] as const as [v, label] (v)}<button type="button" class="btn" aria-pressed={beside === v} data-testid="beside-{v}" onclick={() => { beside = v; if (finding) closeFind(); }}>{label}</button>{/each}</div>
      {#if finding && find.text.trim().length > 1}
        <h3>In the whole manuscript</h3>
        {#if hits.length && find.with}<button type="button" class="btn" data-testid="replace-everywhere" disabled={everywhere.endsWith("…")} onclick={() => replaceAll()}>Replace in every chapter</button>{/if}
        {#if everywhere}<p class="muted" role="status">{everywhere}</p>{/if}
        {#each hits as h, i (i)}<button type="button" class="hit" onclick={() => jump(h)}><small>{m.chapters.find((c) => c.id === h.chapter)?.title}</small>{h.before}<mark>{h.match}</mark>{h.after}</button>{:else}<p class="muted">Not found.</p>{/each}
      {:else if beside === "comments"}<Comments {studio} source={place.scene || place.chapter} text={textOf(m.draft)} {handle} />
      {:else if beside === "references"}<References {studio} document={m.file?.document ?? null} text={textOf(m.draft)} {onPage} />
      {:else}
        <div class="row"><label class="check"><input type="checkbox" checked={m.chapter.locked} data-testid="chapter-lock" onchange={(e) => run(() => m.mark("locked", e.currentTarget.checked))} /> Locked</label><label class="check"><input type="checkbox" checked={m.chapter.is_part} data-testid="chapter-part" onchange={(e) => run(() => m.mark("part", e.currentTarget.checked))} /> Opens a part</label></div>
        {#if m.file?.document && !m.chapter.locked}{#key m.chapter.id}
          <label class="field">Chapter<input value={m.chapter.title} data-testid="chapter-rename" onchange={(e) => { const box = e.currentTarget; void run(() => m.rename("chapter", place!.chapter, box.value)).then((ok) => { if (!ok && m.chapter) box.value = m.chapter.title; }); }} /></label>
          <textarea rows="2" value={m.chapter.synopsis ?? ""} aria-label="What happens in the chapter" placeholder="What happens in the chapter" onchange={(e) => { const t = e.currentTarget.value; void run(() => m.summarize(place!.chapter, t)); }}></textarea>{/key}
        {:else if m.chapter.synopsis}<h3>Chapter</h3><p>{m.chapter.synopsis}</p>{/if}
        {#if before}<details><summary>Before this: {before.title}</summary><p class="synopsis">{before.text}</p></details>{/if}
        <div class="row"><h3>Scenes</h3><button type="button" class="btn icon push" aria-label="New scene" title="New scene" onclick={() => { form = { title: "", synopsis: "" }; dialog = "scene"; }}><Plus size={14} aria-hidden="true" /></button></div>
        {#each list as s, i (s.id)}<SceneCard {m} scene={s} index={i} count={list.length} beats={m.data?.beats_by_scene[s.id] ?? []} own={!!m.file?.by_scene} {run} />{/each}
        {#if m.file?.path && !m.chapter.locked}<button type="button" class="btn" data-testid="separate" onclick={() => run(() => m.separate(place!.chapter))}>Give each scene its own file</button><small>Then scenes can be named, moved and set aside one by one.</small>{/if}
      {/if}
    </aside>
  {/if}
</section>

{#if dialog === "export"}
  <ExportDialog {studio} {print} name={studio.current?.name ?? "Manuscript"} chapters={m.chapters.map((c) => ({ id: c.id, title: c.title }))} ready={() => m.settle()} onClose={() => (dialog = "")} />
{:else if dialog === "settings"}<ManuscriptSettings {studio} onClose={() => (dialog = "")} onSaved={(s) => (about = s)} />
{:else if dialog === "versions" && m.source}<VersionsDialog {studio} path={m.source} title={m.scene?.title ?? m.chapter?.title ?? ""} onClose={() => (dialog = "")} onRestored={() => void run(() => m.reread())} />
{:else if dialog === "reviews"}<ReviewDialog {studio} chapters={m.chapters.map((c) => ({ id: c.id, title: c.title }))} ready={() => m.settle()} onClose={() => (dialog = "")} onChanged={() => void run(() => m.reread())} />
{:else if dialog === "import"}<ImportManuscript {studio} ready={() => m.settle()} onClose={() => (dialog = "")} onDone={() => void m.load()} />
{:else if dialog === "back"}<RecoveryDialog {studio} ready={() => m.settle()} onClose={() => (dialog = "")} onRestored={() => void run(() => m.reread())} />
{:else if dialog === "chapter" || dialog === "scene"}
  <Modal title={dialog === "chapter" ? "New chapter" : "New scene"} onClose={() => (dialog = "")}><form class="st stack" onsubmit={(e) => { e.preventDefault(); void make(); }}>
      <label class="field">Title<input data-autofocus data-testid="chapter-title" bind:value={form.title} /></label>
      <label class="field">What happens<textarea rows="3" bind:value={form.synopsis} placeholder="Optional"></textarea></label>
      {#if problem}<p class="alert" role="alert">{problem}</p>{/if}
      <div class="row"><button class="btn primary push" data-testid="chapter-make" disabled={!form.title.trim()}>Make {dialog}</button></div></form></Modal>
{/if}

<style>
  .writing { display: grid; grid-template-columns: 240px minmax(0, 1fr) 260px; height: 100%; min-height: 0; }
  .writing.focus { position: fixed; inset: 0; z-index: 40; grid-template-columns: minmax(0, 1fr); background: var(--color-bg); }
  .chapters { display: grid; grid-template-columns: minmax(0, 1fr); grid-template-rows: auto minmax(0, 1fr) auto auto; min-height: 0; border-right: 1px solid var(--color-line); background: var(--color-panel); }
  .pad-s { padding: var(--space-2) var(--space-3); border-top: 1px solid var(--color-line); }
  .head { flex-wrap: nowrap; padding: var(--space-2) var(--space-3); }
  .head h2 { min-width: 0; overflow: hidden; font-size: var(--text-base); text-overflow: ellipsis; white-space: nowrap; }
  ol { margin: 0; padding: 0; list-style: none; }
  .chapter { display: flex; }
  .chapter.on { background: var(--accent-soft); box-shadow: inset 2px 0 var(--accent); }
  .name, .scene, .hit { display: grid; flex: 1; min-width: 0; gap: 1px; width: 100%; padding: 8px var(--space-3); border: 0; background: transparent; color: var(--color-text); font: inherit; text-align: left; overflow-wrap: anywhere; cursor: pointer; }
  .name:hover, .scene:hover, .hit:hover { background: var(--color-panel-raised); }
  .part .name { font-weight: 700; text-transform: uppercase; }
  .scene { padding-left: var(--space-5); color: var(--color-text-muted); }
  .scene[aria-current] { color: var(--color-text); font-weight: 600; }
  .moves { display: flex; align-items: center; padding-right: 4px; }
  .moves button { display: grid; padding: 4px; border: 0; background: transparent; color: var(--color-text-muted); cursor: pointer; }
  .moves button:disabled { opacity: 0.3; }
  .stats { display: grid; gap: 6px; padding: var(--space-3); border-top: 1px solid var(--color-line); color: var(--color-text-muted); font-size: var(--text-sm); }
  .stats strong { color: var(--color-text); }
  .stats form { flex-wrap: nowrap; }
  progress { width: 100%; height: 5px; accent-color: var(--accent); }
  .link { padding: 0; border: 0; background: transparent; color: var(--accent-text); font: inherit; text-decoration: underline; cursor: pointer; }
  .desk { display: flex; flex-direction: column; min-width: 0; min-height: 0; }
  .title { padding: var(--space-2) var(--space-3); border-bottom: 1px solid var(--color-line); background: var(--color-panel); }
  .title h2 { font-size: var(--text-base); }
  .note { padding: var(--space-3); border-bottom: 1px solid var(--color-line); color: var(--color-text-muted); }
  .findbar { padding: var(--space-2) var(--space-3); border-bottom: 1px solid var(--color-line); background: var(--color-panel); }
  .st .findbar > input { flex: 1 1 140px; width: auto; }
  .plan { display: grid; align-content: start; gap: var(--space-3); padding: var(--space-3); border-left: 1px solid var(--color-line); background: var(--color-panel); }
  .beside { flex-wrap: nowrap; gap: 4px; }
  .beside .btn { flex: 1; min-height: 30px; padding: 0 4px; font-size: var(--text-xs); }
  .synopsis { color: var(--color-text-muted); white-space: pre-wrap; }
  .hit { display: block; padding: 6px 8px; font-size: var(--text-sm); }
  .hit small { display: block; }
  mark { background: var(--accent-soft); color: inherit; }
  .pad { padding: var(--space-5); }
  @media (max-width: 1250px) { .writing { grid-template-columns: 210px minmax(0, 1fr); } .plan { display: none; } }
</style>
