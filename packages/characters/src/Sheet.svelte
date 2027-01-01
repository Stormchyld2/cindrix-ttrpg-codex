<script lang="ts">
  /** The sheet at the table: what the character is, how they are now, checks, and what they earn. Dice may be rolled by hand. */
  import { DIFFICULTY, type DifficultyId, finalTarget, OUTCOME_LABELS, outcomeBands, resolveD100, stressBand, thresholds } from "@cindrix/mechanics";
  import { Dices, Printer, TrendingUp } from "lucide-svelte";
  import { type Advance, type Character, CREATURE_TEXTS, MAX_LEVEL, newId, skillGain, trainingFor } from "./character";
  import { printed } from "./printed";
  import type { CharacterStudio } from "./studio.svelte";
  import { roman } from "./system";

  let { studio, c, print }: { studio: CharacterStudio; c: Character; print: (title: string, html: string) => void } = $props();
  const s = $derived(studio.system!), w = $derived(studio.worked!);
  const save = () => studio.touched();
  const errors = $derived(w.findings.filter((f) => f.severity === "error").length);
  const stat = (name: string) => w.derived.find((d) => d.name.toLowerCase().startsWith(name))?.value;
  const stress = $derived.by(() => { const p = stat("resilience"); return p === undefined ? null : thresholds(p); });
  const PENALTY = { composed: 0, strained: -5, pressured: -10, overwhelmed: -20 };
  const mood = $derived(stress ? stressBand(c.now.stress, stress) : "composed");
  const die = (n: number) => { const x = new Uint32Array(1); crypto.getRandomValues(x); return (x[0] % n) + 1; };
  const today = () => new Date().toISOString().slice(0, 10);

  // A check
  let what = $state(""), difficulty = $state<DifficultyId>("standard"), helpers = $state(0), other = $state(0), withCompetency = $state(""), roll = $state<number | null>(null);
  const skill = $derived(w.skills.find((x) => x.skill.name === what)), attribute = $derived(w.attributes.find((a) => a.id === what));
  // Only competencies of the skill can help it, and only the one that applies.
  const able = $derived(skill ? w.competencies.filter((x) => x.skill === what && x.bonus) : []);
  const bonus = $derived(able.find((x) => x.id === withCompetency)?.bonus ?? 0);
  const target = $derived(skill || attribute ? finalTarget({ base: skill?.total ?? attribute!.effective, difficulty, helpers, situational: other + bonus }) : null);
  const result = $derived(target !== null && roll !== null && Number.isInteger(roll) && roll >= 1 && roll <= 100 ? OUTCOME_LABELS[resolveD100(roll, target)] : "");
  function check(name: string) { what = name; roll = null; withCompetency = ""; }

  // Growth
  let growing = $state(false), said = $state("");
  let d100 = $state<number | null>(null), d20 = $state<number | null>(null), growth = $state<{ kind: "skill" | "attribute"; what: string } | null>(null);
  const rating = $derived(growth ? (growth.kind === "skill" ? w.skills.find((x) => x.skill.name === growth!.what)?.total : w.attributes.find((a) => a.id === growth!.what)?.base) ?? 0 : 0);
  const gain = (a: Omit<Advance, "id" | "date">) => { c.advances.push({ id: newId(), date: today(), ...a }); };
  function settle() {
    if (!growth || !d100 || (growth.kind === "skill" && !d20)) return;
    const { kind, what: name } = growth;
    const most = kind === "skill" ? s.skillMax : Math.min(s.ceiling, c.species?.ceiling[name] ?? s.ceiling);
    const by = Math.min(most - rating, kind === "skill" ? skillGain(rating, d100, d20!) : d100 > rating ? 1 : 0);
    if (kind === "skill") { const left = (c.marks[name] ?? 0) - 1; if (left > 0) c.marks[name] = left; else delete c.marks[name]; }
    if (by > 0) gain({ kind, what: name, by, note: `D100 ${d100}${kind === "skill" ? `, D20 ${d20}` : ""} against ${rating}` });
    said = by > 0 ? `${name} rises by ${by}, to ${rating + by}.` : `${name} does not rise: ${d100} is not above ${rating}.`;
    growth = null; d100 = d20 = null;
    save();
  }
  let t = $state({ competency: "", hours: 0, method: "", evidence: "" });
  const next = $derived(Math.min(MAX_LEVEL + 1, (w.competencies.find((x) => x.id === t.competency)?.level ?? 0) + 1));
  const progress = $derived(t.competency && next <= MAX_LEVEL ? trainingFor(s, c, t.competency, next) : null);
  function log() {
    if (!t.competency || !(t.hours > 0) || !t.method || next > MAX_LEVEL) return;
    c.training.push({ id: newId(), date: today(), competency: t.competency, level: next, hours: t.hours, method: t.method, evidence: t.evidence });
    t.hours = 0; t.evidence = "";
    save();
  }
  function pass() {
    const x = s.competencies.find((k) => k.id === t.competency)!;
    gain({ kind: "competency", what: x.id, by: 1, note: "Assessment passed" });
    said = `${x.name} is now level ${roman(next)}.`;
    save();
  }
  const signed = (n: number) => (n > 0 ? `+${n}` : String(n));
</script>

<div class="stack" data-testid="universal-sheet">
  {#if errors}<p class="alert">{errors} thing{errors === 1 ? "" : "s"} in this character break{errors === 1 ? "s" : ""} the rules. See Change, Review.</p>{/if}
  <div class="row"><p class="muted">{[c.species?.name, ...c.backgrounds.map((b) => b.name)].filter(Boolean).join(", ")}{c.player ? `. Played by ${c.player}.` : ""}</p>
    {#if c.record}<span class="push"></span>{:else}<button class="btn push" aria-pressed={growing} data-testid="growth" onclick={() => (growing = !growing)}><TrendingUp size={16} />Growth</button>{/if}<button class="btn" onclick={() => print(c.name || "Character", printed(s, c, w))}><Printer size={16} />Print</button></div>
  {#if c.concept}<p>{c.concept}</p>{/if}
  {#if c.record}<dl class="card about">{#each CREATURE_TEXTS.filter(([k]) => c.record![k].trim()) as [k, label] (k)}<dt>{label}</dt><dd>{c.record[k]}</dd>{/each}</dl>{/if}

  <section class="now card" oninput={save} onchange={save} aria-label="Now">
    {#if stat("health") !== undefined}<label class="field">Health, of {stat("health")}<input type="number" min="0" max={stat("health")} data-testid="now-health" value={Math.min(c.now.health ?? stat("health")!, stat("health")!)} oninput={(e) => { c.now.health = Number(e.currentTarget.value); save(); }} /></label>{/if}
    {#if stat("stamina") !== undefined}<label class="field">Stamina, of {stat("stamina")}<input type="number" min="0" max={stat("stamina")} value={Math.min(c.now.stamina ?? stat("stamina")!, stat("stamina")!)} oninput={(e) => { c.now.stamina = Number(e.currentTarget.value); save(); }} /></label>{/if}
    {#if stress}<label class="field">Stress, 0 to 100<input type="number" min="0" max="100" data-testid="now-stress" bind:value={c.now.stress} /><small data-testid="stress-band">{mood[0].toUpperCase() + mood.slice(1)}{PENALTY[mood] ? `, ${PENALTY[mood]} on checks` : ""}. Changes at {stress.strained}, {stress.pressured} and {stress.overwhelmed}.</small></label>{/if}
    <label class="field wide">Injuries and conditions<textarea rows="2" bind:value={c.now.conditions}></textarea></label>
  </section>

  {#if what}
    <section class="card stack" data-testid="check" aria-label="Check">
      <div class="row"><h2>{what} check</h2><button class="btn push" onclick={() => (what = "")}>Close</button></div>
      <div class="grid">
        <label class="field">Difficulty<select bind:value={difficulty}>{#each DIFFICULTY as d (d.id)}<option value={d.id}>{d.label} ({signed(d.modifier)})</option>{/each}</select></label>
        <label class="field">Helpers<select bind:value={helpers}><option value={0}>None</option><option value={1}>One (+5)</option><option value={2}>Two (+10)</option></select></label>
        {#if able.length}<label class="field">Competency that applies<select bind:value={withCompetency}><option value="">None</option>{#each able as x (x.id)}<option value={x.id}>{x.name} (+{x.bonus})</option>{/each}</select></label>{/if}
        <label class="field">Other changes<input type="number" bind:value={other} /></label>
      </div>
      <div class="row"><strong class="big" data-testid="check-target">Target {target}</strong><button class="btn primary" onclick={() => (roll = die(100))}><Dices size={16} />Roll</button><label class="row">or your own D100 <input class="die" type="number" min="1" max="100" data-testid="check-roll" bind:value={roll} /></label>{#if result}<strong data-testid="check-result">{result}</strong>{/if}</div>
      <small>{outcomeBands(target!).filter((b) => b.range).map((b) => `${OUTCOME_LABELS[b.outcome]} ${b.range![0] === b.range![1] ? b.range![0] : `${b.range![0]}–${b.range![1]}`}`).join(" · ")}</small>
      {#if PENALTY[mood]}<small>Stress takes {-PENALTY[mood]} where it applies. Write it under Other changes.</small>{/if}
    </section>
  {/if}

  {#if growing}
    <section class="card stack" data-testid="growth-panel" aria-label="Growth">
      <h2>Growth</h2>
      <p>A skill used in a meaningful scenario earns one mark. Each mark allows one check: a D100 above the rating raises it.</p>
      <div class="grid">
        <label class="field">Give a mark<select value="" onchange={(e) => { const k = e.currentTarget.value; if (k) { c.marks[k] = (c.marks[k] ?? 0) + 1; save(); } e.currentTarget.value = ""; }}><option value="">Choose a skill…</option>{#each w.skills.filter((x) => x.total < s.skillMax) as x (x.skill.name)}<option>{x.skill.name}</option>{/each}</select></label>
        <label class="field">Monthly attribute check<select value="" onchange={(e) => { if (e.currentTarget.value) growth = { kind: "attribute", what: e.currentTarget.value }; e.currentTarget.value = ""; }}><option value="">Choose an attribute…</option>{#each w.attributes as a (a.id)}<option value={a.id}>{a.name}</option>{/each}</select></label>
      </div>
      {#if Object.keys(c.marks).length}<div class="chips">{#each Object.entries(c.marks) as [k, n] (k)}<button class="btn" onclick={() => (growth = { kind: "skill", what: k })}>{k}: {n} mark{n === 1 ? "" : "s"}, check</button>{/each}</div>{/if}
      {#if growth}<div class="row"><strong>{growth.what}, now {rating}</strong><label class="row">D100 <input class="die" type="number" min="1" max="100" bind:value={d100} /></label>{#if growth.kind === "skill"}<label class="row">D20 <input class="die" type="number" min="1" max="20" bind:value={d20} /></label>{/if}<button class="btn" onclick={() => { d100 = die(100); if (growth?.kind === "skill") d20 = die(20); }}><Dices size={16} />Roll</button><button class="btn primary" onclick={settle}>Record</button></div>
        {#if growth.kind === "attribute"}<small>One attribute a month, after at least 30 days in the world and 20 hours of real development, with the gamemaster's yes.</small>{/if}{/if}
      <h3>Training a competency</h3>
      <div class="grid">
        <label class="field">Competency<select bind:value={t.competency}><option value="">Choose…</option>{#each s.competencies as x (x.id)}<option value={x.id}>{x.name}</option>{/each}</select></label>
        <label class="field">Hours<input type="number" min="0" bind:value={t.hours} /></label>
        <label class="field">How<select bind:value={t.method}><option value="">Choose…</option>{#each s.methods as m (m.name)}<option value={m.name}>{m.name} (×{m.multiplier})</option>{/each}</select></label>
        <label class="field">What was done<input bind:value={t.evidence} /></label>
      </div>
      <div class="row"><button class="btn" onclick={log}>Write the hours down</button>{#if progress}<span>{progress.done} of {progress.needed} hours toward level {roman(next)}.</span>{#if progress.needed && progress.done >= progress.needed}<button class="btn primary" onclick={pass}>The assessment was passed</button>{/if}{/if}</div>
      {#if said}<p role="status">{said}</p>{/if}
      {#if c.advances.length}<ul>{#each c.advances.slice(-12).reverse() as a (a.id)}<li>{a.date}: {s.competencies.find((x) => x.id === a.what)?.name ?? a.what} {signed(a.by)}. <small>{a.note}</small></li>{/each}</ul>{/if}
    </section>
  {/if}

  <div class="stats" aria-label="Attributes">{#each w.attributes as a (a.id)}<button onclick={() => check(a.id)} title={`Check ${a.name}`}><small>{a.name}</small><strong>{a.base}</strong>{#if a.modifier}<small>{signed(a.modifier)}, now {a.effective}</small>{/if}</button>{/each}</div>
  <div class="stats plain">{#each w.derived as d (d.name)}<div><small>{d.name}</small><strong>{d.value}{d.unit ? ` ${d.unit}` : ""}</strong></div>{/each}</div>
  <div class="columns">
    <section class="card stack"><h2>Skills</h2><ul class="skills">{#each w.skills as x (x.skill.name)}<li><button data-testid={`check-${x.skill.name}`} title={x.skill.scope} onclick={() => check(x.skill.name)}><span>{x.skill.name} <small>{x.skill.attribute}</small></span><strong>{x.total}</strong></button></li>{/each}</ul></section>
    <div class="stack">
      <section class="card stack"><h2>Competencies</h2>{#if w.competencies.length}<ul>{#each w.competencies as x (x.id)}<li>{x.name} <strong>{roman(x.level)}</strong> <small>{x.skill}{x.bonus ? `, +${x.bonus}` : ""}</small></li>{/each}</ul><small>Development rating {w.rating.toLocaleString("en-US")}.</small>{:else}<p class="muted">None.</p>{/if}</section>
      <section class="card stack"><h2>Goods</h2>{#if c.funds}<p>{c.funds}</p>{/if}{#if c.items.length}<ul>{#each c.items as i (i.id)}<li>{i.name}{i.quantity === 1 ? "" : `, ${i.quantity}`}{i.owner ? ` (${i.owner.toLowerCase()})` : ""}</li>{/each}</ul>{/if}{#if w.load}<small>{w.load.kg.toFixed(1)} of {w.load.capacity.toFixed(1)} kg. {w.load.name}{w.load.penalty !== "None" ? `: ${w.load.penalty}` : ""}.</small>{/if}</section>
      <section class="card stack"><h2>History</h2>
        {#each [["Primary advantage", c.advantage], ["Qualifications", c.qualifications], ["Abilities", c.abilities], ["Languages", c.languages.map((l) => `${l.name} ${l.expressive}/${l.receptive}/${l.reading}/${l.writing}`).join(", ")], ...s.dossier.map((d) => [d.name, c.dossier[d.name] ?? ""])] as [k, v] (k)}{#if v}<div><h3>{k}</h3><p>{v}</p></div>{/if}{/each}
        <label class="field">Notes<textarea rows="4" bind:value={c.now.notes} oninput={save}></textarea></label></section>
    </div>
  </div>
</div>

<style>
  .about { display: grid; grid-template-columns: minmax(120px, auto) minmax(0, 1fr); gap: 6px var(--space-3); } .about dt { color: var(--color-muted); } .about dd { margin: 0; white-space: pre-wrap; }
  .now { display: grid; grid-template-columns: repeat(auto-fit, minmax(min(180px, 100%), 1fr)); gap: var(--space-3); }
  .stats { display: grid; grid-template-columns: repeat(auto-fit, minmax(110px, 1fr)); gap: 8px; }
  .stats > * { display: grid; gap: 2px; padding: 10px; border: 1px solid var(--color-line); border-radius: var(--radius-s); background: var(--color-panel); text-align: left; }
  .stats button { cursor: pointer; } .stats button:hover { border-color: var(--accent); } .stats strong { font-size: 1.5rem; line-height: 1.1; } .plain strong { font-size: var(--text-lg); }
  .columns { display: grid; grid-template-columns: repeat(auto-fit, minmax(min(320px, 100%), 1fr)); gap: var(--space-4); align-items: start; }
  .skills { columns: 2 180px; } .skills li { break-inside: avoid; }
  .skills button { display: flex; justify-content: space-between; gap: 8px; width: 100%; padding: 5px 8px; border: 0; border-radius: var(--radius-s); background: none; text-align: left; cursor: pointer; } .skills button:hover { background: var(--accent-soft); }
  .die { width: 72px !important; } p { white-space: pre-wrap; }
</style>
