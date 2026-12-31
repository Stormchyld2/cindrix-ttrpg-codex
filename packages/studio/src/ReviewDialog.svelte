<script lang="ts">
  /** Copies of the manuscript for readers, and what they send back. Nothing a reader returns changes the text by itself. */
  import { Modal } from "@blackbox/shared-ui";
  import { FolderOpen, Plus } from "lucide-svelte";
  import { untrack } from "svelte";
  import { message } from "./client";
  import { authorOf } from "./ManuscriptSettings.svelte";
  import type { Studio } from "./studio.svelte";
  import TextDiff from "./TextDiff.svelte";

  interface Change { id: string; source: string; title: string; before: string; after: string; after_passage: string; decision: "open" | "accepted" | "rejected" }
  interface Review { review_id: string; round_id: string; reviewer_name: string; reviewer_email?: string | null; purpose: string; created_at: string; package_reference: string; returned_at: string | null; feedback: { about: string; text: string }[]; changes: Change[]; notes: string[] }
  let { studio, chapters, ready, onClose, onChanged }: { studio: Studio; chapters: { id: string; title: string }[]; ready: () => Promise<void>; onClose: () => void; onChanged: () => void } = $props();
  const PURPOSE = [["beta-review", "First readers"], ["editorial-review", "An editor"], ["advance-copy", "An advance copy"], ["playtest", "Playtesters"]] as const;

  let list = $state.raw<Review[]>([]);
  let open = $state("");
  let sending = $state(false);
  let busy = $state(false);
  let error = $state("");
  let sent = $state.raw<{ folder: string; file: string } | null>(null);
  void authorOf(untrack(() => studio)).then((a) => (form.author ||= a.name), () => {});
  let form = $state({ name: "", email: "", purpose: "beta-review", author: "", round: "", message: "", questions: "" });
  let left = $state<Record<string, boolean>>({});
  const rounds = $derived([...new Map(list.map((r) => [r.round_id, r])).values()]);
  const review = $derived(list.find((r) => r.review_id === open) ?? null);
  const waiting = $derived(review?.changes.filter((c) => c.decision === "open") ?? []);
  const label = (p: string) => PURPOSE.find(([v]) => v === p)?.[1] ?? p;
  const date = (at: string) => new Date(at).toLocaleDateString([], { dateStyle: "medium" });

  async function run(f: () => Promise<void>) { if (busy) return; busy = true; error = ""; try { await f(); } catch (e) { error = message(e); } busy = false; }
  const load = async () => { list = await studio.do<Review[]>("list_reviews"); };
  void run(async () => { await load(); sending = !list.length; });
  const send = () => run(async () => {
    await ready();
    const wanted = chapters.filter((c) => !left[c.id]).map((c) => c.id);
    if (!wanted.length) throw new Error("Choose at least one chapter.");
    sent = await studio.do("send_review", { review: { ...$state.snapshot(form), questions: form.questions.split("\n"), chapters: wanted.length === chapters.length ? [] : wanted } });
    form = { ...form, name: "", email: "" };
    await load(); sending = false;
  });
  const back = (what: "folder" | "import") => run(async () => {
    const path = (await studio.client!.pick(what))[0];
    if (!path) return;
    open = await studio.do<string>("return_review", { path });
    sent = null; sending = false;
    await load();
  });
  const decide = (c: Change, decision: Change["decision"]) => run(async () => {
    await ready();
    await studio.do("decide_review", { review: open, change: c.id, decision });
    await load();
    if (decision === "accepted") onChanged();
  });
</script>

<Modal title="Readers and editors" {onClose} width="900px">
  <div class="st stack" data-testid="reviews">
    <div class="row"><button type="button" class="btn" aria-pressed={sending} data-testid="review-new" onclick={() => { sending = !sending; sent = null; }}><Plus size={14} aria-hidden="true" /> New copy for a reader</button>
      <span class="row push"><button type="button" class="btn" disabled={busy} onclick={() => back("import")}>Take back a zip file</button><button type="button" class="btn" disabled={busy} onclick={() => back("folder")}>Take back a folder</button></span></div>
    {#if error}<p class="alert" role="alert">{error}</p>{/if}
    {#if sent}<p class="card" role="status" data-testid="review-made"><strong>{sent.file}</strong> is ready to send. Its folder is beside it. <button type="button" class="btn" onclick={() => studio.documents.openFile(sent!.file)}><FolderOpen size={14} aria-hidden="true" /> Open it</button></p>{/if}
    {#if sending}
      <form class="card stack" onsubmit={(e) => { e.preventDefault(); void send(); }}>
        <p class="muted">Makes a folder and a zip file of ordinary text files, marked for one person. They need no program of yours. You send it yourself.</p>
        <div class="grid"><label class="field">For<input bind:value={form.name} data-autofocus data-testid="review-name" placeholder="Their name" /></label><label class="field">Their e-mail (optional)<input bind:value={form.email} type="email" /></label>
          <label class="field">As<select bind:value={form.purpose}>{#each PURPOSE as [v, l] (v)}<option value={v}>{l}</option>{/each}</select></label><label class="field">Author's name on it<input bind:value={form.author} /></label>
          {#if rounds.length}<label class="field">Round<select bind:value={form.round}><option value="">A new round</option>{#each rounds as r (r.round_id)}<option value={r.round_id}>With {r.reviewer_name}, {date(r.created_at)}</option>{/each}</select></label>{/if}</div>
        <label class="field">A note to them<textarea rows="2" bind:value={form.message}></textarea></label>
        <label class="field">Questions, one on each line<textarea rows="3" bind:value={form.questions} placeholder="Where did you stop reading?"></textarea></label>
        <details><summary>Chapters ({chapters.filter((c) => !left[c.id]).length} of {chapters.length})</summary><div class="chips">{#each chapters as c (c.id)}<label class="chip"><input type="checkbox" checked={!left[c.id]} onchange={(e) => (left[c.id] = !e.currentTarget.checked)} />{c.title}</label>{/each}</div></details>
        <div class="row"><button class="btn primary push" data-testid="review-send" disabled={busy || !form.name.trim()}>Make the copy</button></div>
      </form>
    {/if}
    <div class="sent">
      {#if list.length}<ul class="stack people">{#each list as r (r.review_id)}<li><button type="button" class="btn" aria-pressed={open === r.review_id} data-testid="review" onclick={() => (open = open === r.review_id ? "" : r.review_id)}><span>{r.reviewer_name}</span><small>{label(r.purpose)}, {date(r.created_at)}{r.returned_at ? `, back ${date(r.returned_at)}` : ", not back yet"}</small></button></li>{/each}</ul>{/if}
      {#if review}
        <div class="stack" data-testid="review-open">
          {#if !review.returned_at}<p class="muted">Nothing has come back from {review.reviewer_name} yet. Their copy is in {review.package_reference}.</p>
          {:else}
            {#each review.notes as n, i (i)}<p class="note">{n}</p>{/each}
            {#each review.feedback as f, i (i)}<section class="card"><h3>{f.about}</h3><p class="said">{f.text.replace(/^#+ .*\n+/, "")}</p></section>{/each}
            {#if review.changes.length}<h3>Changes to the text{waiting.length ? `, ${waiting.length} to decide` : ""}</h3>{/if}
            {#each review.changes as c (c.id)}<section class="card stack"><div class="row"><strong>{c.title}</strong>{#if c.decision !== "open"}<small class="push">{c.decision === "accepted" ? "Used" : "Not used"}</small>{/if}</div>
                <TextDiff before={c.before} after={c.after} />{#if !c.before && c.after_passage}<small>After: {c.after_passage.slice(-140)}</small>{/if}
                {#if c.decision !== "accepted"}<div class="row">{#if c.decision === "open"}<button type="button" class="btn push" disabled={busy} onclick={() => decide(c, "rejected")}>Do not use</button>{:else}<button type="button" class="btn push" disabled={busy} onclick={() => decide(c, "open")}>Decide again</button>{/if}<button type="button" class="btn primary" data-testid="change-use" disabled={busy} onclick={() => decide(c, "accepted")}>Use it</button></div>{/if}</section>{/each}
            {#if !review.feedback.length && !review.changes.length}<p class="muted">The copy came back without comments or changes.</p>{/if}
          {/if}
        </div>
      {/if}
    </div>
  </div>
</Modal>

<style>
  .sent { display: grid; grid-template-columns: 230px minmax(0, 1fr); gap: var(--space-4); }
  .people { gap: 4px; }
  .people .btn { display: grid; justify-items: start; gap: 1px; width: 100%; padding: 6px 10px; text-align: left; }
  .people small { font-weight: 400; }
  .said { white-space: pre-wrap; }
  .note { padding-left: 10px; border-left: 2px solid var(--accent); color: var(--color-text-muted); }
  summary { cursor: pointer; }
  details[open] .chips { margin-top: var(--space-2); }
  @media (max-width: 760px) { .sent { grid-template-columns: minmax(0, 1fr); } }
</style>
