<script lang="ts">
  /** Global search: type, arrow keys, Enter jumps to the section. */
  import { Search } from "lucide-svelte";
  import { Modal } from "@blackbox/shared-ui";
  import type { SearchResult } from "@cindrix/services";
  import { extensions } from "../lib/context";
  import { search } from "../lib/search";

  let { onClose, onPick }: { onClose: () => void; onPick: (panelId: string, sectionId: string) => void } = $props();

  let query = $state("");
  let active = $state(0);
  const results = $derived(search(query).slice(0, 30));
  /** Answers of the other sources, such as the open library. Only the newest question may show its answer. */
  let more = $state.raw<{ label: string; results: SearchResult[]; total: number; note?: string }[]>([]);
  let turn = 0;
  $effect(() => {
    const text = query.trim();
    active = 0;
    const mine = ++turn;
    if (!text) { more = []; return; }
    const timer = setTimeout(async () => {
      const all = await Promise.all(extensions.search.list().map(async (s) => {
        try { return { label: s.label, ...(await s.search(text, 20)) }; }
        catch (e) { return { label: s.label, results: [], total: 0, note: `Could not be searched: ${String((e as { message?: unknown })?.message ?? e)}` }; }
      }));
      if (mine === turn) more = all;
    }, 120);
    return () => clearTimeout(timer);
  });
  function pickMore(r: SearchResult) { onClose(); r.open(); }

  function onKeydown(event: KeyboardEvent) {
    if (event.key === "ArrowDown" && results.length) {
      event.preventDefault();
      active = (active + 1) % results.length;
    } else if (event.key === "ArrowUp" && results.length) {
      event.preventDefault();
      active = (active + results.length - 1) % results.length;
    } else if (event.key === "Enter" && results[active]) {
      event.preventDefault();
      pick(active);
    }
  }

  function pick(i: number) {
    const r = results[i];
    onClose();
    onPick(r.panelId, r.sectionId);
  }

  $effect(() => {
    document.getElementById(`search-result-${active}`)?.scrollIntoView?.({ block: "nearest" });
  });
</script>

<Modal title="Search the rules" {onClose} width="640px">
  <div class="search" data-testid="search-modal">
    <label class="search__box">
      <Search size={18} aria-hidden="true" />
      <input
        type="search"
        bind:value={query}
        placeholder="Search tables, procedures and notes (try “cover”, “stress”, “armor”)"
        aria-label="Search the rules"
        data-autofocus
        data-testid="search-input"
        onkeydown={onKeydown}
      />
    </label>
    <div class="search__all no-scrollbar">
    {#each more as m (m.label)}
      {#if m.results.length || m.note}<h3>{m.label}{#if m.total}{" "}({m.total}){/if}</h3>{/if}
      <ul class="search__more">
        {#each m.results as r (r.id)}<li><button type="button" data-testid="search-library-result" onclick={() => pickMore(r)}><span class="search__where">{r.title}<span class="search__rule">{r.where}</span></span><span class="search__snippet">{r.snippet}</span></button></li>{/each}
      </ul>
      {#if m.note}<p class="search__help">{m.note}</p>{/if}
    {/each}
    {#if results.length}<h3>Blackbox GM reference</h3>{/if}
    <ul class="search__results" role="listbox" aria-label="Results">
      {#each results as r, i (r.panelId + r.sectionId)}
        <li role="option" aria-selected={i === active} id="search-result-{i}">
          <button type="button" class:active={i === active} onclick={() => pick(i)} data-testid="search-result">
            <span class="search__where">{r.panelTitle} › {r.sectionTitle}<span class="search__rule">{r.rule}</span></span>
            <span class="search__snippet">{r.snippet}</span>
          </button>
        </li>
      {/each}
    </ul>
    </div>
    {#if query.trim() && !results.length && !more.some((m) => m.results.length)}
      <p class="search__empty" data-testid="search-empty">Nothing matches “{query}”.</p>
    {:else if !query.trim()}
      <p class="search__help"><kbd>↑</kbd> <kbd>↓</kbd> choose · <kbd>Enter</kbd> go to it · <kbd>Esc</kbd> close</p>
    {/if}
  </div>
</Modal>

<style>
  .search {
    display: grid;
    gap: var(--space-3);
  }
  .search__box {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 0 10px;
    border: 1px solid var(--color-line);
    border-radius: var(--radius-s);
    background: var(--color-bg);
    color: var(--color-text-muted);
  }
  input {
    flex: 1;
    min-height: 40px;
    border: 0;
    background: transparent;
    color: var(--color-text);
    font: inherit;
  }
  input:focus {
    outline: none;
  }
  .search__box:focus-within {
    border-color: var(--accent);
  }
  .search__all { max-height: min(56vh, 480px); overflow: hidden auto; }
  h3 { margin: var(--space-2) 0 0; color: var(--color-text-muted); font-size: var(--text-xs); }
  .search__results, .search__more { margin: 0; padding: 0; list-style: none; }
  button {
    display: grid;
    gap: 2px;
    width: 100%;
    padding: 8px 10px;
    border: 0;
    border-bottom: 1px solid var(--color-line-soft);
    background: transparent;
    text-align: left;
    cursor: pointer;
  }
  button:hover,
  button.active {
    background: var(--accent-soft);
  }
  .search__where {
    display: flex;
    justify-content: space-between;
    gap: var(--space-2);
    font-size: var(--text-sm);
    font-weight: 600;
  }
  .search__rule {
    color: var(--color-text-muted);
    font-weight: 500;
  }
  .search__snippet {
    color: var(--color-text-muted);
    font-size: var(--text-xs);
  }
  .search__help,
  .search__empty {
    margin: 0;
    color: var(--color-text-muted);
    font-size: var(--text-sm);
  }
</style>
