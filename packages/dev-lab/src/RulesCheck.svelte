<script lang="ts">
  /** What of the open rules is in force, what can be run, and what is broken. */
  import { type BrokenLink, type Issue, message, type NoteItem, type RuleSection } from "./client";
  import type { DevLab } from "./devLab.svelte";
  let { lab, go }: { lab: DevLab; go?: (path: string) => void } = $props();
  const o = $derived(lab.overview!);
  let tab = $state<"issues" | "sections" | "links" | "search">("issues");
  let issues = $state.raw<Issue[]>([]);
  let sections = $state.raw<RuleSection[]>([]);
  let links = $state.raw<BrokenLink[]>([]);
  let found = $state.raw<{ rules: NoteItem[]; reference: NoteItem[] } | null>(null);
  let query = $state(""), history = $state(false), filter = $state(""), error = $state(""), most = $state(100), kind = $state("");
  $effect(() => {
    void lab.overview;
    const t = tab;
    error = ""; most = 100;
    void (async () => {
      try {
        if (t === "issues") issues = await lab.do("issues");
        else if (t === "sections") sections = await lab.do("sections");
        else if (t === "links") links = await lab.do("links");
      } catch (e) { error = message(e); }
    })();
  });
  async function search(e: SubmitEvent) { e.preventDefault(); error = ""; try { found = await lab.do("search", { query, history }); } catch (x) { error = message(x); } }
  const has = (...t: string[]) => t.join(" ").toLowerCase().includes(filter.trim().toLowerCase());
  const shownIssues = $derived(issues.filter((i) => (!kind || i.kind === kind) && has(i.kind, i.location, i.detail)));
  const shownSections = $derived(sections.filter((s) => has(s.path, s.section, ...s.by)));
  const shownLinks = $derived(links.filter((l) => has(l.source, l.link)));
  const modules = (m: string, on: boolean) => lab.open(lab.source, on ? [...o.modules, m] : o.modules.filter((x) => x !== m));
</script>

{#snippet file(path: string)}{#if go && !path.startsWith("@") && lab.source !== "sample"}<button type="button" class="link" onclick={() => go(path)}>{path}</button>{:else}{path}{/if}{/snippet}
{#snippet more(n: number)}{#if n > most}<button type="button" class="btn" onclick={() => (most += 200)}>Show more ({(n - most).toLocaleString()} left)</button>{/if}{/snippet}

<div class="grid">
  <section class="card stack"><h2>In force</h2><p><strong class="big">{o.sections.toLocaleString()}</strong> sections of rules</p><p class="muted">{o.standing.map(([k, n]) => `${n} ${k}`).join(", ")} of {o.notes} documents</p></section>
  <section class="card stack"><h2>Can be run</h2><p><strong class="big">{o.playable.toLocaleString()}</strong> of {o.sections.toLocaleString()} sections</p><p class="muted">The others can be read and searched, but no test covers them.</p></section>
  <section class="card stack"><h2>Problems</h2><p><strong class="big" data-testid="lab-problems">{o.issues.reduce((a, [, n]) => a + n, 0).toLocaleString()}</strong> found by reading</p><p class="muted">{o.issues.map(([k, n]) => `${n} ${k}`).join(", ") || "None"}</p>{#if o.notices?.length}<p class="muted" data-testid="lab-notices"><strong>{o.notices.reduce((a, [, n]) => a + n, 0)}</strong> notices that are not defects of the rules in force: {o.notices.map(([k, n]) => `${n} ${k}`).join(", ")}. They stay in the list below.</p>{/if}</section>
</div>
{#if o.available.length}<section class="card stack"><h2>Optional modules</h2><div class="chips">{#each o.available as m (m)}<label class="chip"><input type="checkbox" checked={o.modules.includes(m)} disabled={lab.busy} onchange={(e) => modules(m, e.currentTarget.checked)} />{m}</label>{/each}</div><small>For tests only. A campaign's own choices do not change.</small></section>{/if}
<details class="card"><summary>What these tests cannot show</summary><ul class="plain">{#each o.limits as l (l)}<li>{l}</li>{/each}</ul></details>

<section class="card stack">
  <div class="row">
    <div class="chips" role="radiogroup" aria-label="What to list">{#each [["issues", "Problems"], ["sections", "Sections in force"], ["links", "Broken links"], ["search", "Search"]] as const as [id, label] (id)}<label class="chip"><input type="radio" name="lab-list" checked={tab === id} onchange={() => (tab = id)} data-testid="lab-tab-{id}" />{label}</label>{/each}</div>
    {#if tab !== "search"}<input class="filter push" bind:value={filter} placeholder="Filter" aria-label="Filter the list" />{/if}
  </div>
  {#if error}<p class="alert" role="alert">{error}</p>{/if}
  {#if tab === "issues"}
    <select bind:value={kind} aria-label="Kind of problem"><option value="">All kinds</option>{#each [...o.issues, ...(o.notices ?? [])] as [k, n] (k)}<option value={k}>{k} ({n})</option>{/each}</select>
    <table><thead><tr><th>Problem</th><th>Where</th><th>Detail</th></tr></thead><tbody>{#each shownIssues.slice(0, most) as i, n (n)}<tr><td>{i.kind}</td><td>{@render file(i.location)}</td><td>{i.detail}</td></tr>{/each}</tbody></table>{@render more(shownIssues.length)}
  {:else if tab === "sections"}
    <table><thead><tr><th>Section</th><th>Document</th><th>Standing</th><th>Tested by</th></tr></thead><tbody>{#each shownSections.slice(0, most) as s, n (n)}<tr><td>{s.section}</td><td>{@render file(s.path)}</td><td>{s.authority}</td><td>{s.by.join(", ") || "Nothing"}</td></tr>{/each}</tbody></table>{@render more(shownSections.length)}
  {:else if tab === "links"}
    <table><thead><tr><th>In</th><th class="n">Line</th><th>Link</th><th>Why</th></tr></thead><tbody>{#each shownLinks.slice(0, most) as l, n (n)}<tr><td>{@render file(l.source)}<br /><small>{l.source_authority}</small></td><td class="n">{l.line}</td><td>{l.link}</td><td>{l.class.replaceAll("_", " ")}{#if l.candidates.length}<br /><small>Perhaps {l.candidates.slice(0, 3).join(", ")}</small>{/if}</td></tr>{/each}</tbody></table>{@render more(shownLinks.length)}
  {:else}
    <form class="row" onsubmit={search}><input class="filter" bind:value={query} aria-label="Words to find" placeholder="Words to find" data-testid="lab-query" /><button class="btn primary" disabled={!query.trim()}>Search</button><label class="check"><input type="checkbox" bind:checked={history} /> Include proposed, archived and replaced texts</label></form>
    {#if found}{#each [[history ? "Everything" : "In force", found.rules], ["Reference material, not rules", found.reference]] as const as [title, list] (title)}{#if list.length || title !== "Reference material, not rules"}<h3>{title} ({list.length})</h3><ul class="plain">{#each list as n (n.path)}<li><strong>{n.title}</strong> <span class="tag">{n.standing}</span>{#if n.partly_withheld}{" "}<span class="tag">parts not in force</span>{/if}<br /><small>{@render file(n.path)}: {n.basis}</small></li>{/each}</ul>{/if}{/each}{/if}
  {/if}
</section>

<style>
  .filter { flex: 1 1 200px; max-width: 420px; }
  .link { padding: 0; border: 0; background: transparent; color: var(--accent-text); font: inherit; text-align: left; overflow-wrap: anywhere; cursor: pointer; }
  .link:hover { text-decoration: underline; }
  summary { cursor: pointer; } details ul { padding-top: var(--space-3); }
</style>
