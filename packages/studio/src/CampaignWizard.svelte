<script lang="ts">
  /** Make a campaign: quickly, step by step, or empty. Nothing is written until the last button. */
  import { Modal } from "@blackbox/shared-ui";
  import { ArrowLeft, ArrowRight, Compass, FilePlus2, FolderOpen, Plus, Trash2, Zap } from "lucide-svelte";
  import {
    buildCampaignInput, CAMPAIGN_LENGTHS, CAMPAIGN_STRUCTURES, type Choice, CREATURE_TYPES, emptyDraft, type EntryDraft, ERAS, FACTION_ATTITUDES,
    firstInvalidStep, genreLabel, GENRES, GUIDED_STEPS, HOUSE_RULE_MODES, LOCATION_TYPES, NPC_DISPOSITIONS, NPC_ROLES, PARTY_ORIGINS, plannedFiles,
    PLAY_MODES, RULES_PACKS, rulesName, rulesPack, SCHEDULES, SETTING_ORIGINS, SETTING_SCALES, type SetupMode, THREAT_LEVELS, toneLabel, TONES,
    validateEssentials, validateGuidedStep, WORLD_CATEGORIES, WORLD_MODES,
  } from "./campaignWizard";
  import { message } from "./client";
  import type { Studio } from "./studio.svelte";

  /** `edition` is the version of the open rules library, offered as the edition. */
  let { studio, edition = "", onClose, onCreated }: { studio: Studio; edition?: string; onClose: () => void; onCreated?: () => void } = $props();

  // svelte-ignore state_referenced_locally (only the first value matters)
  let draft = $state({ ...emptyDraft(), edition });
  let parent = $state("");
  let mode = $state<SetupMode | null>(null);
  let step = $state(0);
  let furthest = $state(0);
  let saving = $state(false);
  let error = $state("");
  let content = $state<HTMLElement>();

  const last = GUIDED_STEPS.length - 1;
  const pack = $derived(rulesPack(draft.rulesPackId));
  const progression = $derived(pack.progressions.find((p) => p.id === draft.progressionType));
  const started = $derived(progression && draft.startingLevel.trim() ? `${progression.label}: ${draft.startingLevel.trim()}` : "");
  const planned = $derived(plannedFiles(draft));
  const named = (list: Choice[], id: string) => list.find((c) => c.id === id)?.label ?? "";
  const folderName = $derived(draft.name.trim().replace(/[\u0000-\u001f<>:"/\\|?*]/g, "-").replace(/[. ]+$/, ""));

  // The campaign gets a folder of its own inside the chosen one.
  $effect(() => {
    const p = parent.trim().replace(/^"|"$/g, "").replace(/[\\/]+$/, "");
    draft.projectRoot = p && folderName ? `${p}${p.includes("\\") && !p.includes("/") ? "\\" : "/"}${folderName}` : "";
  });

  function choose(m: SetupMode) { mode = m; draft.mode = m; step = 0; furthest = 0; error = ""; }
  function to(n: number) { step = n; furthest = Math.max(furthest, n); error = ""; content?.scrollTo?.(0, 0); }
  function next() { error = validateGuidedStep(step, draft) ?? ""; if (!error) to(step + 1); }
  function back() { if (step > 0) to(step - 1); else { mode = null; error = ""; } }
  async function browse() {
    try { parent = (await studio.client!.pick("folder"))[0] ?? parent; } catch (e) { error = message(e); }
  }
  async function create() {
    if (saving) return;
    if (mode === "guided") {
      const bad = firstInvalidStep(draft);
      if (bad) step = bad.step;
      error = bad?.error ?? "";
    } else error = validateEssentials(draft) ?? "";
    if (error) return;
    saving = true;
    try {
      const made = await studio.client!.call<{ manifest: { project_id: string } }>("create_campaign", { input: buildCampaignInput($state.snapshot(draft) as typeof draft) });
      await studio.enter(made.manifest.project_id);
      onCreated?.();
      onClose();
    } catch (e) { error = message(e); }
    saving = false;
  }
  function pickPack(id: string) {
    draft.rulesPackId = id;
    draft.edition = id === "cindrix-foundation" ? edition : (rulesPack(id).editions[0]?.id ?? "");
  }
  const blank = (): EntryDraft => ({ name: "", kind: "", description: "", detail: "" });
</script>

{#snippet head(text: string, hint = "")}<div class="wide"><strong>{text}</strong>{#if hint}<br /><small>{hint}</small>{/if}</div>{/snippet}
{#snippet chips(name: string, list: Choice[], value: string, pick: (id: string) => void)}
  <div class="chips wide" role="radiogroup" aria-label={name}>{#each list as c (c.id)}<label class="chip"><input type="radio" {name} checked={value === c.id} onchange={() => pick(c.id)} />{c.label}</label>{/each}</div>
{/snippet}
{#snippet cards(name: string, list: (Choice & { hint: string })[], value: string, pick: (id: string) => void)}
  <div class="grid wide" role="radiogroup" aria-label={name}>{#each list as c (c.id)}<label class="option"><input type="radio" {name} checked={value === c.id} onchange={() => pick(c.id)} /><span><strong>{c.label}</strong><small>{c.hint}</small></span></label>{/each}</div>
{/snippet}
{#snippet pickOne(label: string, options: readonly string[], value: string, set: (v: string) => void)}
  <label class="field">{label}<select {value} onchange={(e) => set(e.currentTarget.value)}><option value="">Not decided</option>{#each options as o (o)}<option>{o}</option>{/each}</select></label>
{/snippet}
{#snippet adder(prompt: string, noun: string, add: () => void)}<div class="row"><strong>{prompt}</strong><button type="button" class="btn push" onclick={add}><Plus size={14} aria-hidden="true" /> Add {noun}</button></div>{/snippet}
{#snippet remover(title: string, remove: () => void)}<div class="row"><strong>{title}</strong><button type="button" class="btn icon push" aria-label="Remove {title}" onclick={remove}><Trash2 size={14} aria-hidden="true" /></button></div>{/snippet}
{#snippet entries(rows: EntryDraft[], noun: string, prompt: string, kind: string, kinds: readonly string[] | null, detail: string, details: readonly string[] | null, set: (r: EntryDraft[]) => void)}
  {@render adder(prompt, noun, () => set([...rows, blank()]))}
  {#each rows as row, i}
    <div class="card stack">{@render remover(`${noun} ${i + 1}`, () => set(rows.filter((_, n) => n !== i)))}
      <div class="grid"><label class="field">Name<input bind:value={row.name} /></label>
        {#if kinds}{@render pickOne(kind, kinds, row.kind, (v) => (row.kind = v))}{:else}<label class="field">{kind}<input bind:value={row.kind} /></label>{/if}
        {#if details}{@render pickOne(detail, details, row.detail, (v) => (row.detail = v))}{/if}
        <label class="field wide">Description<textarea rows="2" bind:value={row.description}></textarea></label></div></div>
  {/each}
{/snippet}
{#snippet essentials()}
  <label class="field wide">Campaign name<input data-autofocus data-testid="wizard-name" bind:value={draft.name} placeholder="The Ashes of Varn" /></label>
  <div class="field wide"><label class="field">Where to keep it<span class="pick"><input data-testid="wizard-folder" bind:value={parent} placeholder="The folder that will hold the campaign's folder" /><button type="button" class="btn" onclick={browse}><FolderOpen size={15} aria-hidden="true" /> Browse</button></span></label>
    <small>{draft.projectRoot ? `The campaign's folder will be ${draft.projectRoot}` : "A folder with the campaign's name is made there."}</small></div>
{/snippet}
{#snippet rules()}
  {@render cards("Rules", RULES_PACKS.map((p) => ({ id: p.id, label: p.name, hint: p.description })), draft.rulesPackId, pickPack)}
  {#if draft.rulesPackId === "custom-homebrew"}<label class="field wide">System name<input bind:value={draft.customSystemName} placeholder="The game you are running" /></label>{/if}
{/snippet}

<Modal title="New campaign" {onClose} width="980px">
  <div class="st wizard" data-testid="campaign-wizard">
    {#if !mode}
      <p class="muted">Every way makes the same folders and files, and everything can be changed afterwards.</p>
      <div class="grid">
        <button type="button" class="way card" data-testid="wizard-quick" onclick={() => choose("quick-start")}><Zap size={22} aria-hidden="true" /><strong>Quick start</strong><small>A name, a folder and the rules. Gamemaster guides and random tables are included.</small></button>
        <button type="button" class="way card" onclick={() => choose("guided")}><Compass size={22} aria-hidden="true" /><strong>Guided builder</strong><small>Ten steps through rules, world, party, NPCs, story and first session. Skip what you have not decided.</small></button>
        <button type="button" class="way card" onclick={() => choose("blank")}><FilePlus2 size={22} aria-hidden="true" /><strong>Blank campaign</strong><small>Only the folders and campaign files.</small></button>
      </div>
    {:else}
      <div class="body" class:guided={mode === "guided"}>
        {#if mode === "guided"}
          <nav class="scroll" aria-label="Steps">{#each GUIDED_STEPS as label, i}<button type="button" class="step" aria-current={i === step ? "step" : undefined} disabled={i > furthest || saving} onclick={() => to(i)}><span>{i + 1}</span>{label}</button>{/each}</nav>
        {/if}
        <div class="scroll page" bind:this={content}>
          {#if mode !== "guided"}
            <div class="grid">{@render essentials()}{@render head("Which rules?")}{@render rules()}
              {#if mode === "quick-start"}<label class="field wide">Premise<textarea rows="3" bind:value={draft.premise} placeholder="Optional. One or two sentences you would tell your players."></textarea></label>{/if}</div>
          {:else if step === 0}
            <div class="grid">{@render essentials()}
              {@render head("What genre fits best?")}{@render chips("Genre", GENRES, draft.genre, (id) => (draft.genre = id))}
              {#if draft.genre === "custom" || draft.genre === "mixed"}<label class="field wide">Describe the genre<input bind:value={draft.genreCustom} /></label>{/if}
              {@render head("What tone?", "Pick as many as fit.")}
              <div class="chips wide" role="group" aria-label="Tone">{#each TONES as t (t.id)}<label class="chip"><input type="checkbox" checked={draft.tones.includes(t.id)} onchange={() => (draft.tones = draft.tones.includes(t.id) ? draft.tones.filter((x) => x !== t.id) : [...draft.tones, t.id])} />{t.label}</label>{/each}</div>
              {#if draft.tones.includes("custom")}<label class="field wide">Describe the tone<input bind:value={draft.toneCustom} /></label>{/if}
              <label class="field wide">Premise<textarea rows="3" bind:value={draft.premise} placeholder="A sentence or two you would tell your players at the table."></textarea></label>
              <label class="field">Gamemaster<input bind:value={draft.gmName} /></label>
              <label class="field">Planned first session<input type="date" bind:value={draft.startDate} /></label></div>
          {:else if step === 1}
            <div class="grid">{@render head("Which rules?")}{@render rules()}
              {#if pack.editions.length > 1}{@render chips("Edition", pack.editions, draft.edition, (id) => (draft.edition = id))}{:else if !pack.editions.length}<label class="field wide">Edition or version<input bind:value={draft.edition} placeholder="Optional" /></label>{/if}
              {@render head("How do characters start?")}{@render chips("Progression", pack.progressions, draft.progressionType, (id) => (draft.progressionType = id))}
              {#if progression}<label class="field wide">{progression.input}<input bind:value={draft.startingLevel} placeholder={progression.placeholder} /></label>{/if}
              {@render head("How do they advance?")}{@render chips("Advancement", pack.advancement, draft.advancement, (id) => (draft.advancement = id))}
              {#if draft.advancement === "custom"}<label class="field wide">Describe it<input bind:value={draft.advancementCustom} /></label>{/if}
              {@render head("House rules?")}{@render cards("House rules", HOUSE_RULE_MODES, draft.houseRulesMode, (id) => (draft.houseRulesMode = id))}
              {#if draft.houseRulesMode === "modified" || draft.houseRulesMode === "custom"}<label class="field wide">House rules<textarea rows="4" bind:value={draft.houseRules} placeholder="One per line. Saved as a page under Rules & Mechanics."></textarea></label>{/if}
              <label class="field wide">What characters may use<textarea rows="2" bind:value={draft.allowedContent} placeholder="Optional, one per line. Kept with the campaign; not enforced."></textarea></label>
              <label class="field wide">Character notes<textarea rows="2" bind:value={draft.creationNotes} placeholder="Options that are out, required backgrounds, ties to the setting"></textarea></label></div>
          {:else if step === 2}
            <div class="grid">{@render head("What kind of world?")}{@render cards("World", WORLD_MODES, draft.worldMode, (id) => (draft.worldMode = id as typeof draft.worldMode))}
              {#if draft.worldMode === "new"}
                <label class="field wide">Name of the world<input bind:value={draft.worldName} /></label>
                {@render cards("Origin", SETTING_ORIGINS, draft.worldOrigin, (id) => (draft.worldOrigin = id))}
                {@render head("How large is it?")}{@render chips("Scale", SETTING_SCALES, draft.worldScale, (id) => (draft.worldScale = id))}
                {#if draft.worldScale === "custom"}<label class="field wide">Describe the scale<input bind:value={draft.worldScaleCustom} /></label>{/if}
                {@render head("Which era?")}{@render chips("Era", ERAS, draft.era, (id) => (draft.era = id))}
                {#if draft.era === "custom"}<label class="field wide">Describe the era<input bind:value={draft.eraCustom} /></label>{/if}
                <label class="field wide">What makes it different?<textarea rows="4" bind:value={draft.worldNotes}></textarea></label>
              {/if}</div>
          {:else if step === 3}
            <div class="stack">{@render head("Which parts of the world do you want to start on?", "Each answer becomes a page. Nothing is made for areas you leave off.")}
              <div class="chips" role="group" aria-label="Areas">{#each WORLD_CATEGORIES as c (c.id)}<label class="chip"><input type="checkbox" bind:checked={draft.categories[c.id].enabled} />{c.label}</label>{/each}</div>
              {#each WORLD_CATEGORIES.filter((c) => draft.categories[c.id].enabled) as c (c.id)}
                {@const v = draft.categories[c.id]}
                <section class="card stack" aria-label={c.label}><h2>{c.label}</h2>
                  {#each c.questions as q (q.key)}<label class="field">{q.label}<textarea rows="2" bind:value={v.answers[q.key]} placeholder={q.placeholder ?? ""}></textarea></label>{/each}
                  {#if c.entries}{@const spec = c.entries}
                    {@render adder(spec.prompt, spec.noun.toLowerCase(), () => (v.entries = [...v.entries, { name: "", fields: {} }]))}
                    {#each v.entries as row, i}<div class="card stack">{@render remover(`${spec.noun} ${i + 1}`, () => (v.entries = v.entries.filter((_, n) => n !== i)))}
                      <div class="grid"><label class="field">Name<input bind:value={row.name} /></label>
                        {#each spec.fields as f (f.key)}{#if f.options}{@render pickOne(f.label, f.options, row.fields[f.key] ?? "", (x) => (row.fields[f.key] = x))}{:else}<label class="field">{f.label}<input bind:value={row.fields[f.key]} /></label>{/if}{/each}</div></div>{/each}
                  {/if}</section>
              {/each}</div>
          {:else if step === 4}
            <div class="stack"><div class="grid"><label class="field">Players expected<input bind:value={draft.expectedPlayers} placeholder="4" /></label><label class="field">Name of the party<input bind:value={draft.partyName} /></label>
                {@render head("How does the party begin?")}{@render cards("Party start", PARTY_ORIGINS, draft.partyOrigin, (id) => (draft.partyOrigin = id))}</div>
              {#if started}<p class="muted">Characters start at {started}.</p>{/if}
              {@render adder("Who is playing?", "player", () => (draft.players = [...draft.players, { player_name: "", character_name: "", concept: "" }]))}
              {#each draft.players as p, i}<div class="card stack">{@render remover(`Player ${i + 1}`, () => (draft.players = draft.players.filter((_, n) => n !== i)))}
                <div class="grid"><label class="field">Player<input bind:value={p.player_name} /></label><label class="field">Character<input bind:value={p.character_name} /></label><label class="field wide">Concept<input bind:value={p.concept} /></label></div></div>{/each}
              <small>A character name makes a page for that character. Sheets are made in the Character Creator.</small></div>
          {:else if step === 5}
            <div class="stack">{@render adder("Which NPCs matter?", "NPC", () => (draft.npcs = [...draft.npcs, { name: "", disposition: "neutral", role: "", motivation: "", description: "" }]))}
              {#each draft.npcs as n, i}<div class="card stack">{@render remover(`NPC ${i + 1}`, () => (draft.npcs = draft.npcs.filter((_, x) => x !== i)))}
                <div class="grid"><label class="field">Name<input bind:value={n.name} /></label><label class="field">Toward the party<select bind:value={n.disposition}>{#each NPC_DISPOSITIONS as d (d.id)}<option value={d.id}>{d.label}</option>{/each}</select></label>
                  {@render pickOne("Role", NPC_ROLES, n.role, (v) => (n.role = v))}<label class="field">Wants<input bind:value={n.motivation} /></label><label class="field wide">Description<textarea rows="2" bind:value={n.description}></textarea></label></div></div>{/each}
              {@render entries(draft.creatures, "creature", "Which creatures will they meet?", "Type", CREATURE_TYPES, "Threat", THREAT_LEVELS, (r) => (draft.creatures = r))}
              {@render entries(draft.factions, "faction", "Which groups pull strings?", "Goal", null, "Toward the party", FACTION_ATTITUDES, (r) => (draft.factions = r))}</div>
          {:else if step === 6}
            <div class="grid">{@render head("How is it structured?")}{@render cards("Structure", CAMPAIGN_STRUCTURES, draft.storyStructure, (id) => (draft.storyStructure = id))}
              {@render head("How long will it run?")}{@render chips("Length", CAMPAIGN_LENGTHS, draft.storyLength, (id) => (draft.storyLength = id))}
              <label class="field wide">Central conflict<textarea rows="3" bind:value={draft.centralConflict} placeholder="Who wants what, and what happens if the heroes do nothing?"></textarea></label>
              <label class="field">First adventure<input bind:value={draft.startingAdventure} /></label><label class="field">What draws the characters in<input bind:value={draft.startingAdventureSummary} /></label>
              {#if draft.storyLength !== "one-shot"}{#if draft.storyStructure !== "episodic"}<label class="field wide">Larger arcs<textarea rows="3" bind:value={draft.arcs} placeholder="One per line"></textarea></label>{/if}<label class="field wide">Side quests<textarea rows="3" bind:value={draft.sideQuests} placeholder="One per line"></textarea></label>{/if}</div>
          {:else if step === 7}
            <div class="stack"><label class="field">Where does it begin?<input bind:value={draft.startingLocation} /></label>
              {@render entries(draft.locations, "location", "Which other places matter early?", "Type", LOCATION_TYPES, "", null, (r) => (draft.locations = r))}
              <label class="field">Maps you already have<textarea rows="3" bind:value={draft.mapReferences} placeholder="One path or note per line"></textarea></label></div>
          {:else if step === 8}
            <div class="grid">{@render head("How will you play?")}{@render cards("Play", PLAY_MODES, draft.playMode, (id) => (draft.playMode = id as typeof draft.playMode))}
              {@render head("Which dice?")}{@render chips("Dice", [{ id: "physical", label: "Physical dice" }, { id: "digital", label: "The dice tray" }], draft.dice, (id) => (draft.dice = id as typeof draft.dice))}
              {#if draft.playMode !== "digital"}<label class="check wide"><input type="checkbox" bind:checked={draft.playerDisplay} /> Show maps and handouts on a second screen</label>{/if}
              {@render head("How often?")}{@render chips("Schedule", SCHEDULES, draft.schedule, (id) => (draft.schedule = id))}
              <label class="field">Session length<input bind:value={draft.sessionLength} placeholder="3 hours" /></label><label class="check"><input type="checkbox" bind:checked={draft.sessionZero} /> The first session is a Session Zero</label>
              <label class="field wide">Title of the first session<input bind:value={draft.firstSessionTitle} placeholder={draft.sessionZero ? "Session Zero" : "Session 1"} /></label>
              <label class="field wide">How does it open?<textarea rows="3" bind:value={draft.firstSessionNotes}></textarea></label>
              <label class="field wide">Private notes<textarea rows="3" bind:value={draft.gmNotes} placeholder="Secrets and reminders your players must not see"></textarea></label></div>
          {:else}
            <div class="stack"><div><h2>{draft.name || "Unnamed campaign"}</h2><p class="muted">{[rulesName(draft), genreLabel(draft), toneLabel(draft)].filter(Boolean).join(" · ")}</p><small>{draft.projectRoot}</small></div>
              <div class="grid">{#each [
                ["Rules", [rulesName(draft), started, named(HOUSE_RULE_MODES, draft.houseRulesMode)], 1],
                ["World", draft.worldMode === "new" ? [draft.worldName || "New world", named(SETTING_SCALES, draft.worldScale), named(ERAS, draft.era)] : ["Decide later"], 2],
                ["Areas", [String(WORLD_CATEGORIES.filter((c) => draft.categories[c.id].enabled).length)], 3],
                ["Players", [draft.expectedPlayers && `${draft.expectedPlayers} expected`, `${draft.players.length} added`], 4],
                ["NPCs, creatures, factions", [`${draft.npcs.length}, ${draft.creatures.length}, ${draft.factions.length}`], 5],
                ["Story", [named(CAMPAIGN_STRUCTURES, draft.storyStructure), named(CAMPAIGN_LENGTHS, draft.storyLength)], 6],
                ["Places", [draft.startingLocation, `${draft.locations.length} added`], 7],
                ["Sessions", [named(PLAY_MODES, draft.playMode), draft.schedule], 8],
              ] as [string, string[], number][] as [label, value, at] (label)}<button type="button" class="way card" onclick={() => to(at)}><strong>{label}</strong><small>{value.filter(Boolean).join(" · ") || "Not decided"}</small></button>{/each}</div>
              <h3>{planned.length} files will be made, besides the folders</h3><ul class="planned">{#each planned as f, i (i)}<li>{f}</li>{/each}</ul></div>
          {/if}
        </div>
      </div>
      {#if error}<p class="alert" role="alert">{error}</p>{/if}
      <div class="row">
        <button type="button" class="btn" onclick={back} disabled={saving}><ArrowLeft size={15} aria-hidden="true" /> Back</button>
        {#if mode === "guided" && step < last}
          <button type="button" class="btn push" onclick={() => to(step + 1)} disabled={saving || step === 0}>Skip</button><button type="button" class="btn primary" onclick={next}>Next <ArrowRight size={15} aria-hidden="true" /></button>
        {:else}<button type="button" class="btn primary push" data-testid="wizard-create" onclick={create} disabled={saving}>{saving ? "Making the campaign…" : "Create campaign"}</button>{/if}
      </div>
    {/if}
  </div>
</Modal>

<style>
  .wizard { display: grid; gap: var(--space-3); }
  .way { display: grid; align-content: start; gap: 6px; color: var(--color-text); font: inherit; text-align: left; cursor: pointer; }
  .way:hover { border-color: var(--accent); background: var(--color-panel-raised); }
  .body { display: grid; height: min(62dvh, 620px); min-height: 0; }
  .guided { grid-template-columns: 210px minmax(0, 1fr); gap: var(--space-4); }
  .page { padding: 2px; }
  .step { display: flex; align-items: baseline; gap: 8px; width: 100%; padding: 7px 8px; border: 0; border-left: 2px solid transparent; background: transparent; color: var(--color-text); font: inherit; text-align: left; cursor: pointer; }
  .step[aria-current] { border-left-color: var(--accent); background: var(--accent-soft); font-weight: 600; }
  .step span { min-width: 1.4em; color: var(--color-text-muted); }
  .pick { display: flex; gap: 8px; }
  .pick .btn { flex: none; }
  .planned { columns: 2; color: var(--color-text-muted); }
  @media (max-width: 760px) { .guided { grid-template-columns: minmax(0, 1fr); grid-template-rows: auto minmax(0, 1fr); } .guided nav { max-height: 110px; } .planned { columns: 1; } }
</style>
