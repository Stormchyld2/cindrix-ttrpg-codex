<script lang="ts">
  /**
   * Someone new, from what the rules in use offer: their ready values and their rolled tables. Each part can be rolled
   * again, chosen or written over, and the result becomes an ordinary record. Nothing is made up by the program.
   */
  import { diceTray } from "@blackbox/dice-tray";
  import { isRecord, type Kind, KINDS } from "@cindrix/characters";
  import { Dices } from "lucide-svelte";
  import { campaign } from "../../lib/campaign.svelte";
  import { COLLECTION_BY_KEY } from "../../lib/collections";
  import { library, people } from "../../lib/context";
  import { join } from "../../lib/fight";
  import { cellsOf, rowFor, type Table, tables } from "../../lib/tables.svelte";
  import { tools } from "../../lib/tools.svelte";
  import { tray } from "../../lib/tray.svelte";

  $effect(() => { void library.vault; void tables.refresh("library"); });
  const blackbox = $derived(campaign.value.game === "blackbox");
  const field = (k: string) => COLLECTION_BY_KEY.npcs.fields.find((f) => f.key === k)?.options ?? [];
  const quick = $derived(people.system?.quick ?? []);
  /** Rolled tables that say they are about people who are met. One copy of each: the rules' own before a reference to them. */
  const about = $derived.by(() => {
    const out = new Map<string, Table>();
    for (const t of tables.list) if (t.roll && /\b(npcs?|persona(lity)?|demeano(u)?r|motivation|creature traits?|names?)\b/i.test(t.name)) { const k = `${t.name.toLowerCase()} ${t.roll.sides}`, was = out.get(k); if (!was || (was.class.standing !== "rules" && t.class.standing === "rules")) out.set(k, t); }
    return [...out.values()].slice(0, 12);
  });

  let kind = $state<Kind>("npc"), name = $state(""), concept = $state(""), values = $state(""), archetype = $state(""), tier = $state("");
  let cells = $state.raw<Record<string, string[][]>>({});
  $effect(() => {
    const list = about;
    void library.vault?.digest;
    let here = true;
    void Promise.all(list.map(async (t) => [t.key, await cellsOf(t).catch(() => [])] as const)).then((x) => { if (here) cells = Object.fromEntries(x); });
    return () => { here = false; };
  });
  const say = (t: Table, row: number) => (cells[t.key]?.[row] ?? []).slice(1).join(" · ");
  let got = $state<Record<string, { n: number; text: string }>>({});
  let said = $state(""), made = $state("");
  /** A name that is rolled goes into the name, unless the GM wrote one. */
  const naming = (t: Table) => /\bnames?\b/i.test(t.name);
  let given = "";
  const any = <T,>(list: T[]) => list[crypto.getRandomValues(new Uint32Array(1))[0] % list.length];
  async function roll(t: Table) {
    const r = await diceTray.roll({ expression: `${t.roll!.count}d${t.roll!.sides}`, label: t.name, purpose: "table", source: "gm-console" });
    const row = r ? rowFor(t, r.total) : -1;
    if (r && row >= 0 && naming(t)) { if (!name.trim() || name === given) name = given = say(t, row) || (cells[t.key]?.[row]?.[0] ?? ""); }
    if (r && row >= 0) got = { ...got, [t.key]: { n: r.total, text: say(t, row) } };
  }
  async function all() {
    said = "";
    if (quick.length) values = any(quick).name;
    if (blackbox) { archetype = any(field("archetype").filter((o) => o.value))?.value ?? ""; tier ||= field("tier")[0]?.value ?? ""; }
    for (const t of about) await roll(t);
  }
  const traits = $derived(about.filter((t) => got[t.key]?.text && !naming(t)).map((t) => `${t.name.replace(/^RT-\d+\s*[—–-]\s*/, "")}: ${got[t.key].text}`));
  const text = $derived([concept, ...traits].filter(Boolean).join("\n"));
  function again() { name = ""; concept = ""; got = {}; made = ""; }

  function character() {
    people.create(kind);
    const c = people.current, q = quick.find((x) => x.name === values);
    if (!c) { said = people.problem || "The open rules cannot make a character."; return; }
    const scores = q ? { ...q.scores } : c.scores;
    people.change(c.id, { name: name.trim() || "Unnamed", concept: text, scores, ...(c.record ? { record: { ...c.record, role: q?.name ?? "", behavior: traits.join("\n") } } : {}) });
    people.editing = false;
    made = `person:${c.id}`;
    said = isRecord(kind) ? "Added to the characters." : "Added to the characters. Its remaining steps are in the Character Creator.";
  }
  function roster() {
    const id = campaign.add("npcs", { name: name.trim() || "Unnamed", notes: text, ...(blackbox ? { ...(archetype ? { archetype } : {}), ...(tier ? { tier } : {}) } : {}) });
    made = `npc:${id}`; said = "Added to the NPC roster.";
  }
</script>

<div class="st tight" data-testid="npc-tool">
  <div class="line"><button type="button" class="btn primary" data-testid="npc-all" onclick={all} disabled={!about.length && !quick.length && !blackbox}><Dices size={15} aria-hidden="true" /> Roll everything</button><button type="button" class="btn" onclick={again}>Clear</button></div>
  <div class="line"><label class="field fill">Name<input bind:value={name} data-testid="npc-name" /></label><label class="field fill">Kind<select bind:value={kind} data-testid="npc-kind">{#each KINDS.filter(([k]) => k !== "player") as [k, label] (k)}<option value={k}>{label}</option>{/each}</select></label></div>
  {#if quick.length}<label class="field">Ready values<select bind:value={values} data-testid="npc-values"><option value="">None</option>{#each quick as q (q.name)}<option value={q.name}>{q.name} ({Object.entries(q.scores).map(([k, n]) => `${k} ${n}`).join(", ")})</option>{/each}</select></label>{/if}
  {#if blackbox}<div class="line"><label class="field fill">Archetype<select bind:value={archetype}>{#each field("archetype") as o (o.value)}<option value={o.value}>{o.label}</option>{/each}</select></label><label class="field fill">Skill tier<select bind:value={tier}><option value="">(default)</option>{#each field("tier") as o (o.value)}<option value={o.value}>{o.label}</option>{/each}</select></label></div>{/if}
  {#each about as t (t.key)}
    <div class="field"><div class="line"><button type="button" class="linkish fill" title={t.document} onclick={() => t.source === "library" && tray.go(t.path, t.anchor)}>{t.name}</button><button type="button" class="btn icon" aria-label="Roll {t.name}" data-testid="npc-roll" onclick={() => roll(t)}><Dices size={14} aria-hidden="true" /></button></div>
      <select aria-label={t.name} data-testid="npc-trait" value={got[t.key]?.n ?? ""} onchange={(e) => { const n = Number(e.currentTarget.value), { [t.key]: _, ...rest } = got; got = n ? { ...rest, [t.key]: { n, text: say(t, rowFor(t, n)) } } : rest; }}><option value="">Not chosen</option>{#each cells[t.key] ?? [] as r, i (i)}{@const lo = t.roll!.rows[i]?.[0] ?? 0}<option value={got[t.key] && rowFor(t, got[t.key].n) === i ? got[t.key].n : lo}>{r.slice(0, 2).join(" · ")}</option>{/each}</select></div>
  {/each}
  {#if !about.length}<p class="note">The open library has no rolled table about people. Write them yourself.</p>{/if}
  <label class="field">Who they are<textarea rows="2" bind:value={concept}></textarea></label>
  <div class="line">{#if people.system}<button type="button" class="btn primary" data-testid="npc-character" onclick={character}>Make a character</button>{/if}<button type="button" class="btn" data-testid="npc-roster" onclick={roster}>Add to the NPC roster</button></div>
  {#if said}<p role="status" class="note" data-testid="npc-said">{said}</p>{/if}
  {#if made}<div class="line"><button type="button" class="btn" data-testid="npc-join" onclick={() => { said = join(made) || "Added to the encounter."; }}>Add to the encounter</button>{#if made.startsWith("person:")}<button type="button" class="btn" onclick={() => { people.openId = made.slice(7); people.editing = false; tools.open("sheet"); }}>Open the sheet</button>{/if}</div>{/if}
</div>

<style>
  .st { display: grid; gap: 8px; } p { margin: 0; }
</style>
