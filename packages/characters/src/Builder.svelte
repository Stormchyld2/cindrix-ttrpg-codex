<script lang="ts">
  /** The steps of making a character, in the order of the open rules. Nothing is locked: any step can be changed at any time. */
  import { BookOpen, Check, Dices, Plus, X } from "lucide-svelte";
  import { isRecord, KINDS, bandOf, type Character, type Finding, levelCost, mayFinish, MAX_LEVEL, newId, randomScores, type Stage } from "./character";
  import type { CharacterStudio } from "./studio.svelte";
  import { type Background, roman, type Source } from "./system";

  let { studio, c, onSource }: { studio: CharacterStudio; c: Character; onSource: (path: string, anchor: string, from: "library" | "campaign") => void } = $props();
  const s = $derived(studio.system!), w = $derived(studio.worked!), uses = $derived(studio.host.uses());
  const save = () => studio.touched();
  const STEPS: { id: Stage | "review"; title: string; rule?: string }[] = [
    { id: "concept", title: "Concept", rule: "dossier" }, { id: "species", title: "Species" }, { id: "backgrounds", title: "Backgrounds", rule: "shares" }, { id: "attributes", title: "Attributes and age", rule: "limits" },
    { id: "skills", title: "Skills", rule: "skills" }, { id: "competencies", title: "Competencies" }, { id: "history", title: "History and languages", rule: "languages" }, { id: "resources", title: "Goods and funds", rule: "carry" }, { id: "review", title: "Review" },
  ];
  // A module that is off leaves no trace, unless this character already uses it.
  // The game may list its own stages, order and words (a table of Creation stage and Title in its rules or the campaign's). Without one, these stay.
  const listed = $derived(s.workflow ? s.workflow.map((w) => { const d = STEPS.find((x) => x.id === w.id)!; return { ...d, title: w.title || d.title }; }) : STEPS);
  const steps = $derived(listed.filter((x) => x.id !== "species" || uses.species || c.species));
  let at = $state<Stage | "review">("concept");
  const step = $derived(steps.find((x) => x.id === at) ?? steps[0]);
  const of = (id: string) => w.findings.filter((f) => f.stage === id);
  const worst = (list: Finding[]) => (list.some((f) => f.severity === "error") ? "error" : list.some((f) => f.severity === "warning") ? "warning" : "fine");
  const KIND = { occupation: "Occupation", class: "Class", background: "Other background" };
  const int = (e: Event) => { const n = Math.trunc(Number((e.currentTarget as HTMLInputElement).value)); return Number.isFinite(n) ? n : 0; };
  const put = (o: Record<string, number>, k: string, n: number) => { if (n) o[k] = n; else delete o[k]; save(); };

  // Backgrounds
  const fresh = (): Background => ({ name: "", kind: "background", award: {}, skills: {}, alternatives: [], competencies: {}, notes: "" });
  const offered = $derived(s.backgrounds.filter((b) => uses.classes || b.kind !== "class"));
  function choose(i: number, name: string) {
    const found = offered.find((b) => b.name === name);
    const b = structuredClone(found ? $state.snapshot(found) as Background : fresh());
    delete b.source;
    // A second background gives no attribute points and no full set of grants.
    if (i > 0) { b.award = {}; b.skills = {}; b.competencies = {}; b.alternatives = []; }
    c.backgrounds[i] = b;
    if (i === 0) c.replaced = null;
    save();
  }
  let pick = $state<Record<number, string>>({});

  // Attributes
  function method(m: Character["method"]) {
    c.method = m;
    c.scores = Object.fromEntries(s.attributes.map((a, i) => [a.id, m === "points" ? s.start : m === "array" ? s.array[i] ?? 0 : randomScores(s, c.dice)?.[i] ?? 0]));
    save();
  }
  function roll() {
    const n = new Uint32Array(6);
    crypto.getRandomValues(n);
    // 2^32 is not a multiple of 20, but the difference is under one in two hundred million.
    c.dice = [...n].map((x) => (x % 20) + 1);
    method("random");
  }
  const values = $derived(c.method === "array" ? s.array : c.method === "random" ? (randomScores(s, c.dice) ?? []) : []);
  /** Give an attribute one of the values, and its old value to the attribute that had it. */
  function assign(id: string, v: number) {
    const other = s.attributes.find((a) => a.id !== id && c.scores[a.id] === v);
    if (other) c.scores[other.id] = c.scores[id];
    c.scores[id] = v;
    save();
  }
  const band = $derived(bandOf(s, c.age, c.species));

  // Competencies
  let find = $state(""), inSkill = $state("");
  const shown = $derived(s.competencies.filter((x) => (!inSkill || x.skill === inSkill) && (!find.trim() || `${x.id} ${x.name} ${x.skill}`.toLowerCase().includes(find.trim().toLowerCase()))));
  const row = $derived(new Map(w.competencies.map((x) => [x.id, x])));
  let by = $state("");
</script>

{#snippet findings(list: Finding[])}
  {#if list.length}<ul class="found">{#each list as f (f.text)}<li class={f.severity}>{f.text}{#if f.allowed}<small> Allowed by {f.allowed}.</small>{/if}</li>{/each}</ul>{/if}
{/snippet}
{#snippet source(key: string)}
  {@const x: Source | undefined = s.sources[key]}
  {#if x}<button class="link" onclick={() => onSource(x.path, x.anchor, x.from)}><BookOpen size={14} />The rule: {x.document}, {x.section}</button>{/if}
{/snippet}

<div class="build" data-testid="builder">
  <nav class="steps" aria-label="Steps">
    {#each steps as x, i (x.id)}{@const state = x.id === "review" ? worst(w.findings) : worst(of(x.id))}
      <button aria-current={at === x.id ? "step" : undefined} data-testid={`step-${x.id}`} data-state={state} onclick={() => (at = x.id)}><span class="dot">{#if state === "fine"}<Check size={12} />{:else}{i + 1}{/if}</span>{x.title}</button>
    {/each}
  </nav>

  <div class="stack" oninput={save} onchange={save}>
    <div class="row"><h2>{step.title}</h2>{#if step.rule}<span class="push">{@render source(step.rule)}</span>{/if}</div>

    {#if step.id === "concept"}
      <div class="grid">
        <label class="field">Name<input bind:value={c.name} data-testid="c-name" /></label>
        <label class="field">Player<input bind:value={c.player} /></label>
        <label class="field">Kind<select bind:value={c.kind}>{#each KINDS.filter(([k]) => !isRecord(k)) as [k, label] (k)}<option value={k}>{label}</option>{/each}</select></label>
      </div>
      <label class="field">Who they are, in a sentence or two<textarea rows="3" bind:value={c.concept}></textarea></label>
      <div class="grid">{#each s.dossier as d (d.name)}<label class="field">{d.name}<textarea rows="2" placeholder={d.about} bind:value={() => c.dossier[d.name] ?? "", (v) => (c.dossier[d.name] = v)}></textarea></label>{/each}</div>
      <small>None of this gives points. It is the character's story.</small>
    {:else if step.id === "species"}
      <label class="field">Species<select data-testid="c-species" value={c.species?.name ?? ""} onchange={(e) => { const f = s.species.find((x) => x.name === e.currentTarget.value); c.species = f ? structuredClone($state.snapshot(f) as typeof f) : null; if (c.species) delete c.species.source; save(); }}><option value="">None: the reference rules</option>{#each s.species as x (x.name)}<option>{x.name}</option>{/each}{#if c.species && !s.species.some((x) => x.name === c.species!.name)}<option>{c.species.name}</option>{/if}</select></label>
      {#if c.species}{@const x = c.species}
        <div class="card stack"><p>{Object.entries(x.change).map(([k, v]) => `${k} ${v > 0 ? "+" : ""}${v}`).join(", ") || "No attribute change"}</p>{#if x.notes}<p>{x.notes}</p>{/if}</div>
      {/if}
      {#if !s.species.length}<p class="muted">Neither the library nor this campaign has a species. Write one under Backgrounds and species.</p>{/if}
    {:else if step.id === "backgrounds"}
      <p>{s.backgroundPoints} skill points come from one to three backgrounds. The first also gives {s.award} attribute points. No skill gets more than {s.backgroundCap}.</p>
      {#each c.backgrounds as b, i (i)}
        {@const share = s.shares[c.backgrounds.length - 1]?.[i] ?? 0}{@const used = Object.values(b.skills).reduce((x, y) => x + y, 0)}
        <fieldset class="card stack" data-testid={`background-${i}`}>
          <legend>{i === 0 ? "First background" : i === 1 ? "Second background" : "Third background"}</legend>
          <div class="grid">
            {#if offered.length}<label class="field">From the rules<select value={offered.some((x) => x.name === b.name) ? b.name : ""} onchange={(e) => choose(i, e.currentTarget.value)}><option value="">My own</option>{#each offered as x (x.name)}<option value={x.name}>{x.name} ({KIND[x.kind].toLowerCase()})</option>{/each}</select></label>{/if}
            <label class="field">Name<input bind:value={b.name} data-testid={`background-name-${i}`} /></label>
            <label class="field">Kind<select bind:value={b.kind}>{#each Object.entries(KIND) as [k, label] (k)}{#if k !== "class" || uses.classes || b.kind === "class"}<option value={k}>{label}</option>{/if}{/each}</select></label>
          </div>
          {#if i === 0}<div><h3>Attribute award ({Object.values(b.award).reduce((x, y) => x + y, 0)} of {s.award})</h3><div class="numbers">{#each s.attributes as a (a.id)}<label>{a.id}<input type="number" min="0" max="3" data-testid={`award-${a.id}`} value={b.award[a.id] ?? 0} oninput={(e) => put(b.award, a.id, int(e))} /></label>{/each}</div></div>{/if}
          <div>
            <h3>Skill points ({used} of {share})</h3>
            <ul class="lines">{#each Object.keys(b.skills) as k (k)}<li><span>{k}</span><input type="number" min="0" step="5" max={s.backgroundCap} aria-label={`${b.name} points in ${k}`} value={b.skills[k]} oninput={(e) => { b.skills[k] = int(e); save(); }} /><button class="btn icon" aria-label={`Take ${k} away`} onclick={() => { delete b.skills[k]; save(); }}><X size={14} /></button></li>{/each}</ul>
            <div class="row"><select aria-label="Add a skill" data-testid={`background-skill-${i}`} bind:value={() => pick[i] ?? "", (v) => { if (v) { b.skills[v] = Math.max(0, Math.min(s.backgroundCap, i ? (Object.keys(b.skills).length ? 5 : 10) : share - used)); save(); } pick[i] = ""; }}><option value="">Add a skill…</option>{#each s.skills.filter((x) => !(x.name in b.skills)) as x (x.name)}<option>{x.name}</option>{/each}</select></div>
          </div>
          {#if i === 0 && b.alternatives.length}
            <div class="grid">
              <label class="field">Replace a skill<select value={c.replaced?.skill ?? ""} onchange={(e) => { const v = e.currentTarget.value; c.replaced = v ? { skill: v, by: c.replaced?.by || b.alternatives[0], reason: c.replaced?.reason ?? "" } : null; save(); }}><option value="">None</option>{#each Object.keys(b.skills) as k (k)}<option>{k}</option>{/each}</select></label>
              {#if c.replaced}<label class="field">With<select bind:value={c.replaced.by}>{#each b.alternatives as k (k)}<option>{k}</option>{/each}</select></label><label class="field">Why, and who allowed it<input bind:value={c.replaced.reason} /></label>{/if}
            </div>
          {/if}
          {#if Object.keys(b.competencies).length}<p>Gives {Object.entries(b.competencies).map(([id, n]) => `${s.competencies.find((x) => x.id === id)?.name ?? id} ${roman(n)}`).join(", ")}.</p>{/if}
          <label class="field">History that backs it<textarea rows="2" bind:value={b.notes}></textarea></label>
          <div class="row"><button class="btn danger" onclick={() => { c.backgrounds.splice(i, 1); if (!i) c.replaced = null; save(); }}><X size={14} />Take this background away</button></div>
        </fieldset>
      {/each}
      {#if c.backgrounds.length < s.shares.length}<button class="btn" data-testid="add-background" onclick={() => { c.backgrounds.push(fresh()); save(); }}><Plus size={16} />Add a background</button>{/if}
    {:else if step.id === "attributes"}
      <div class="chips" role="radiogroup" aria-label="Method">
        <label class="chip"><input type="radio" name="method" checked={c.method === "points"} onchange={() => method("points")} />Spend points</label>
        {#if s.array.length}<label class="chip"><input type="radio" name="method" data-testid="method-array" checked={c.method === "array"} onchange={() => method("array")} />Standard values</label>{/if}
        {#if s.random}<label class="chip"><input type="radio" name="method" checked={c.method === "random"} onchange={() => method("random")} />Roll</label>{/if}
      </div>
      {#if c.method === "points"}<p>Every attribute starts at {s.start}. The scores must add up to <strong>{s.before}</strong>: {w.spent.attributes} now. None may go below {s.start - s.reclaim}.</p>
      {:else if c.method === "array"}<p>Give each attribute one of {s.array.join(", ")}. Choosing a value trades it with the attribute that has it.</p>
      {:else}
        <div class="row"><button class="btn" onclick={roll}><Dices size={16} />{c.dice.length ? "Roll again" : "Roll the dice"}</button><span>or write your own rolls:</span>{#each [0, 1, 2, 3, 4, 5] as i (i)}<input class="die" type="number" min="1" max="20" aria-label={`Die ${i + 1}`} value={c.dice[i] ?? ""} onchange={(e) => { const d = Array.from({ length: 6 }, (_, k) => c.dice[k] ?? 0); d[i] = int(e); c.dice = d; method("random"); }} />{/each}</div>
        <p class="muted">The rules allow one roll. A new roll is for the table to decide.</p>
      {/if}
      <div class="wide-table"><table>
        <thead><tr><th>Attribute</th><th>Score</th><th>Award</th>{#if c.species}<th>Species</th>{/if}<th>Age</th><th>Base</th><th>Passing change</th><th>Now</th></tr></thead>
        <tbody>{#each w.attributes as a (a.id)}<tr>
          <th scope="row" title={s.attributes.find((x) => x.id === a.id)?.governs}>{a.name}</th>
          <td>{#if c.method === "points"}<input type="number" aria-label={`${a.name} score`} data-testid={`score-${a.id}`} value={a.generated} oninput={(e) => { c.scores[a.id] = int(e); save(); }} />{:else}<select aria-label={`${a.name} score`} data-testid={`score-${a.id}`} value={a.generated} onchange={(e) => assign(a.id, Number(e.currentTarget.value))}>{#each [...new Set([a.generated, ...values])].sort((x, y) => y - x) as v (v)}<option value={v}>{v}</option>{/each}</select>{/if}</td>
          <td>{a.award || ""}</td>{#if c.species}<td>{a.species || ""}</td>{/if}<td>{a.trade || ""}</td><td><strong>{a.base}</strong></td>
          <td><input type="number" aria-label={`${a.name} passing change`} value={a.modifier} oninput={(e) => put(c.modifiers, a.id, int(e))} /></td><td>{a.effective}</td>
        </tr>{/each}</tbody>
      </table></div>
      <div class="grid">
        <label class="field">Starting age<input type="number" min="0" data-testid="c-age" bind:value={() => c.age || null, (v) => (c.age = Math.trunc(Number(v) || 0))} /></label>
        {#if band?.points}
          <label class="field">Move points from<select value={c.trade?.from ?? ""} onchange={(e) => { const v = e.currentTarget.value; c.trade = v ? { from: v, to: c.trade?.to || band.to[0], points: c.trade?.points || 1 } : null; save(); }}><option value="">No trade</option>{#each band.from as k (k)}<option>{k}</option>{/each}</select></label>
          {#if c.trade}<label class="field">Into<select bind:value={c.trade.to}>{#each band.to as k (k)}<option>{k}</option>{/each}</select></label><label class="field">Points (up to {band.points})<input type="number" min="1" max={band.points} bind:value={c.trade.points} /></label>{/if}
        {:else if c.trade}<button class="btn" onclick={() => { c.trade = null; save(); }}>Take the age trade back</button>{/if}
      </div>
      {#if band}<small>{band.label}. {band.note}</small>{/if}
      <dl class="stats">{#each w.derived as d (d.name)}<div><dt>{d.name}</dt><dd>{d.value}{d.unit ? ` ${d.unit}` : ""}</dd></div>{/each}</dl>
    {:else if step.id === "skills"}
      <p><strong>{s.personalPoints - w.spent.personal}</strong> of {s.personalPoints} personal points left. At most {s.personalCap} in a skill{band?.skillCap ? `, and ${band.skillCap} in one of them` : ""}, and no skill starts above {s.skillCeiling}.</p>
      <div class="wide-table"><table>
        <thead><tr><th>Skill</th><th>Base</th><th>Background</th><th>Personal</th><th>Total</th></tr></thead>
        <tbody>{#each w.skills as x (x.skill.name)}<tr><th scope="row">{x.skill.name} <small>{x.skill.attribute}. {x.skill.scope}</small></th><td>{x.base}</td><td>{x.background || ""}</td><td><input type="number" min="0" max={band?.skillCap || s.personalCap} aria-label={`Personal points in ${x.skill.name}`} data-testid={`personal-${x.skill.name}`} value={x.personal} oninput={(e) => put(c.personal, x.skill.name, int(e))} /></td><td><strong>{x.start}</strong></td></tr>{/each}</tbody>
      </table></div>
    {:else if step.id === "competencies"}
      {#if s.competencyPoints}<p><strong>{s.competencyPoints - w.spent.competencies}</strong> of {s.competencyPoints} competency points left.</p>
      {:else}<p class="alert">The rules leave the number of competency points to each campaign. Set "Personal competency points" under Backgrounds and species. Levels a background gives need no points.</p>{/if}
      <div class="grid"><label class="field">Find<input type="search" bind:value={find} data-testid="find-competency" /></label><label class="field">Skill<select bind:value={inSkill}><option value="">All skills</option>{#each s.skills as x (x.name)}<option>{x.name}</option>{/each}</select></label></div>
      <ul class="lines comp">{#each shown.slice(0, 60) as x (x.id)}{@const r = row.get(x.id)}
        <li><span><strong>{x.name}</strong><small>{x.id} · {x.skill} · complexity {x.complexity}{x.needs.length ? ` · needs ${x.needs.map((n) => n.name).join(", ")}` : ""}</small></span>
          <select aria-label={`Level of ${x.name}`} data-testid={`level-${x.id}`} value={r?.start ?? 0} onchange={(e) => put(c.competencies, x.id, Number(e.currentTarget.value) > (r?.given ?? 0) ? Number(e.currentTarget.value) : 0)}>{#each Array.from({ length: MAX_LEVEL + 1 }, (_, n) => n).filter((n) => n >= (r?.given ?? 0)) as n (n)}<option value={n}>{n ? roman(n) : "None"}{n > (r?.given ?? 0) ? ` (${levelCost(x.complexity, r?.given ?? 0, n)} points)` : n ? " (background)" : ""}</option>{/each}</select></li>{/each}</ul>
      {#if shown.length > 60}<small>{shown.length - 60} more. Search or choose a skill to see them.</small>{/if}
      {#if w.competencies.length}<div class="card stack"><h3>Chosen</h3><ul>{#each w.competencies as x (x.id)}<li>{x.name} {roman(x.start)}{x.bonus ? `, +${x.bonus} where it applies` : ""}{x.cost ? `, ${x.cost} points` : ""}</li>{/each}</ul><small>Development rating {w.rating.toLocaleString("en-US")}.</small></div>{/if}
    {:else if step.id === "history"}
      <label class="field">Primary advantage: one contact, access, workflow, familiarity or mentor<textarea rows="2" bind:value={c.advantage} data-testid="c-advantage"></textarea></label>
      <label class="field">Qualifications and credentials<textarea rows="2" bind:value={c.qualifications}></textarea></label>
      <label class="field">Abilities, and the record each comes from<textarea rows="2" bind:value={c.abilities}></textarea></label>
      <h3>Languages</h3>
      {#each c.languages as l, i (i)}<div class="row card"><input aria-label="Language" placeholder="Language" class="grow" bind:value={l.name} />{#each ["expressive", "receptive", "reading", "writing"] as const as k (k)}<label class="field">{k}<select bind:value={l[k]}>{#each s.languages as x (x.rating)}<option value={x.rating} title={x.capability}>{x.rating}</option>{/each}</select></label>{/each}<button class="btn icon" aria-label={`Take ${l.name || "this language"} away`} onclick={() => { c.languages.splice(i, 1); save(); }}><X size={14} /></button></div>{/each}
      <button class="btn" onclick={() => { const most = s.languages.at(-1)?.rating ?? 0; c.languages.push({ name: "", expressive: c.languages.length ? 1 : most, receptive: c.languages.length ? 1 : most, reading: 0, writing: 0, note: "" }); save(); }}><Plus size={16} />Add a language</button>
      <ul class="muted">{#each s.languages as x (x.rating)}<li>{x.rating}: {x.capability}</li>{/each}</ul>
    {:else if step.id === "resources"}
      <label class="field">Starting funds, in the campaign's own money<input bind:value={c.funds} data-testid="c-funds" /></label>
      {#each c.items as x, i (x.id)}<div class="row card"><input aria-label="Item" placeholder="Item" class="grow" bind:value={x.name} /><label class="field">Number<input type="number" min="0" bind:value={x.quantity} /></label><label class="field">kg each<input type="number" min="0" step="0.1" bind:value={x.kg} /></label><label class="field">Belongs to<select bind:value={x.owner}><option value="">The character</option><option>Borrowed</option><option>Institution</option><option>Shared</option></select></label><button class="btn icon" aria-label={`Take ${x.name || "this item"} away`} onclick={() => { c.items.splice(i, 1); save(); }}><X size={14} /></button></div>{/each}
      <button class="btn" onclick={() => { c.items.push({ id: newId(), name: "", quantity: 1, kg: 0, owner: "", note: "" }); save(); }}><Plus size={16} />Add an item</button>
      {#if w.load}<p>{w.load.kg.toFixed(1)} of {w.load.capacity.toFixed(1)} kg: {w.load.name}{w.load.penalty !== "None" ? `. ${w.load.penalty}` : ""}.</p>{/if}
    {:else}
      {#if !w.findings.length}<p>Nothing is open.</p>{/if}
      {#each steps.filter((x) => x.id !== "review" && of(x.id).length) as x (x.id)}<div class="card stack"><div class="row"><h3>{x.title}</h3><button class="btn push" onclick={() => (at = x.id)}>Go there</button></div>
        <ul class="found">{#each of(x.id) as f (f.text)}<li class={f.severity}>{f.text}{#if f.allowed}<small> Allowed by {f.allowed}. <button class="link" onclick={() => { c.exceptions = c.exceptions.filter((e) => e.finding !== f.text); save(); }}>Take back</button></small>{:else if f.severity !== "info" && by.trim()}<button class="link" onclick={() => { c.exceptions.push({ finding: f.text, by: by.trim() }); save(); }}>Allow this</button>{/if}</li>{/each}</ul></div>{/each}
      {#if w.findings.some((f) => f.severity !== "info")}<label class="field">To allow an exception, write who allows it<input bind:value={by} placeholder="The gamemaster's name" /></label>{/if}
      <div class="row">
        <button class="btn primary" data-testid="finish" disabled={!mayFinish(w)} onclick={() => { c.finished ||= new Date().toISOString().slice(0, 10); save(); studio.editing = false; }}>{c.finished ? "Back to the sheet" : "Finish the character"}</button>
        {#if !mayFinish(w)}<span class="muted">Errors must be put right or allowed first.</span>{/if}
      </div>
    {/if}
    {#if step.id !== "review"}{@render findings(of(step.id))}{@const next = steps[steps.findIndex((x) => x.id === step.id) + 1]}{#if next}<button class="btn next" onclick={() => (at = next.id)}>Next: {next.title}</button>{/if}{/if}
  </div>
</div>

<style>
  .build { display: grid; grid-template-columns: 200px minmax(0, 1fr); gap: var(--space-5); align-items: start; }
  .steps { display: grid; gap: 2px; position: sticky; top: 0; }
  .steps button { display: flex; align-items: center; gap: 10px; padding: 8px 10px; border: 0; border-radius: var(--radius-s); background: none; text-align: left; cursor: pointer; }
  .steps button:hover { background: var(--color-panel-raised); }
  .steps button[aria-current] { background: var(--accent-soft); font-weight: 600; }
  .dot { display: grid; place-items: center; width: 22px; height: 22px; flex: none; border: 1px solid var(--color-line); border-radius: 99px; font-size: var(--text-xs); }
  [data-state="error"] .dot { border-color: #b4484b; } [data-state="warning"] .dot { border-color: #b98a2f; } [data-state="fine"] .dot { border-color: var(--accent); color: var(--accent); }
  .found { display: grid; gap: 6px; }
  .found li { padding: 6px 10px; border-left: 3px solid var(--color-line); background: var(--color-panel); }
  .found .error { border-color: #b4484b; } .found .warning { border-color: #b98a2f; }
  .numbers { display: flex; flex-wrap: wrap; gap: 8px; margin-top: 6px; } .numbers label { display: grid; gap: 2px; width: 64px; color: var(--color-text-muted); font-size: var(--text-xs); }
  .lines { display: grid; gap: 6px; margin: 6px 0; }
  .lines li { display: grid; grid-template-columns: minmax(0, 1fr) 90px 34px; gap: 8px; align-items: center; }
  .comp li { grid-template-columns: minmax(0, 1fr) 170px; padding: 6px 0; border-bottom: 1px solid var(--color-line); } .comp span { display: grid; }
  table { width: 100%; border-collapse: collapse; } th, td { padding: 5px 8px; border-bottom: 1px solid var(--color-line); text-align: right; } th:first-child { text-align: left; font-weight: 600; } tbody th small { display: block; font-weight: 400; }
  td input, td select { max-width: 84px; margin-left: auto; }
  .wide-table { min-width: 0; overflow-x: auto; scrollbar-width: none; }
  .die { width: 62px !important; } .grow { flex: 1 1 200px; width: auto !important; }
  .stats { display: grid; grid-template-columns: repeat(auto-fit, minmax(120px, 1fr)); gap: 8px; margin: 0; } .stats div { padding: 8px 10px; border: 1px solid var(--color-line); border-radius: var(--radius-s); } dt { color: var(--color-text-muted); font-size: var(--text-xs); } dd { margin: 0; font-size: var(--text-lg); font-weight: 600; }
  .link { display: inline-flex; align-items: center; gap: 5px; padding: 0; border: 0; background: none; color: var(--accent); text-decoration: underline; cursor: pointer; text-align: left; }
  .next { justify-self: end; } fieldset { margin: 0; } legend { padding: 0 6px; font-weight: 600; }
  @media (max-width: 1100px) { .build { grid-template-columns: minmax(0, 1fr); } .steps { position: static; display: flex; flex-wrap: wrap; } }
</style>
