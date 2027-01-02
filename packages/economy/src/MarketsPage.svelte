<script lang="ts">
  /** Places that sell, what they have, and what it costs there. */
  import { Modal } from "@blackbox/shared-ui";
  import { MARKET_STATES } from "@cindrix/mechanics";
  import { onMount } from "svelte";
  import { Plus, Settings, ShoppingCart, Trash2, Undo2 } from "lucide-svelte";
  import { amountOf, buy, CONDITIONS, type Good, type Line, type Market, MERCHANT_RATE, newId, offer, quote, sell, show, stateOf, undo } from "./economy";
  import type { LibraryGood } from "./goods";
  import LineEditor from "./LineEditor.svelte";
  import type { EconomyStudio } from "./studio.svelte";

  let { studio, go }: { studio: EconomyStudio; go: () => void } = $props();
  onMount(() => studio.hush());
  const e = $derived(studio.now);
  let chosen = $state(""), find = $state(""), name = $state(""), buyer = $state(""), dialog = $state<"" | "market" | "good" | "library" | "sell">("");
  const m = $derived(e.markets.find((x) => x.id === chosen) ?? e.markets[0]);
  const categories = $derived([...new Set((m?.goods ?? []).map((g) => g.category))].sort());
  const shown = $derived((m?.goods ?? []).filter((g) => `${g.name} ${g.category}`.toLowerCase().includes(find.trim().toLowerCase())));
  let basket = $state<Record<string, number>>({}), agreeing = $state(false), agreed = $state.raw<Line[] | null>([]), access = $state(false);
  const wants = $derived(Object.entries(basket).filter(([id, n]) => n > 0 && m?.goods.some((g) => g.id === id)).map(([good, quantity]) => ({ good, quantity })));
  const q = $derived(m ? quote(m, wants) : null);
  const means = $derived(studio.owner(buyer)?.means ?? null);
  let last = $state("");

  const edit = (patch: Partial<Market>) => studio.change({ markets: e.markets.map((x) => (x.id === m!.id ? { ...x, ...patch } : x)) });
  const open = (d: typeof dialog) => { dialog = d; studio.hush(); };
  function clear() { basket = {}; agreeing = false; agreed = []; access = false; }
  function purchase() {
    if (agreeing && !agreed) { studio.problems = ["One of the lines is not filled in."]; return; }
    const r = buy(e, m!.id, buyer, wants, { date: studio.host.today(), accessMet: access, ...(agreeing ? { agreed: agreed! } : {}) }, studio.owned);
    if (studio.settle(r, "Bought. The goods are with the buyer.")) { last = r.ok ? r.done.id : ""; clear(); }
  }
  const takeBack = () => { if (studio.settle(undo(e, last, studio.host.today(), studio.owned), "The purchase is taken back.")) last = ""; };
  /** What one costs now, with the supply as it is. */
  const now = (x: Good) => { const f = stateOf(m!, x.category).factor; return x.price === null ? "no price" : f === null ? "unavailable" : show(e, x.kind, quote({ ...m!, goods: [{ ...x, stock: null }] }, [{ good: x.id, quantity: 1 }]).amount); };
  // One article.
  let g = $state({ id: "", name: "", category: "", kind: "", price: "", stock: "", kg: "", access: "", note: "" });
  const decimals = (kind: string) => e.kinds.find((k) => k.id === kind)?.decimals ?? 0;
  const plain = (n: number, d: number) => (d ? `${Math.floor(n / 10 ** d)}.${String(n % 10 ** d).padStart(d, "0")}` : String(n));
  function article(x?: Good) { g = x ? { ...x, price: x.price === null ? "" : plain(x.price, decimals(x.kind)), stock: x.stock === null ? "" : String(x.stock), kg: x.kg ? String(x.kg) : "" } : { id: "", name: "", category: "", kind: m?.accepts[0] ?? e.kinds[0]?.id ?? "", price: "", stock: "", kg: "", access: "", note: "" }; open("good"); }
  function saveGood() {
    const price = g.price.trim() ? amountOf(g.price, decimals(g.kind)) : null, stock = g.stock.trim() ? amountOf(g.stock, 0) : null, kg = g.kg.trim() ? Number(g.kg) : 0;
    const wrong = [!g.name.trim() && "Give it a name.", g.price.trim() && (price === null || price < 0 || !g.kind) && "The price is not an amount of that kind.", g.stock.trim() && (stock === null || stock < 0) && "The stock is not a whole number.", !(kg >= 0) && "The weight is not a number."].filter((x): x is string => !!x);
    if (wrong.length) { studio.problems = wrong; return; }
    const good: Good = { id: g.id || newId(), name: g.name.trim(), category: g.category.trim(), kind: g.kind, price, stock, kg, access: g.access.trim(), note: g.note.trim() };
    if (edit({ goods: g.id ? m!.goods.map((x) => (x.id === g.id ? good : x)) : [...m!.goods, good] })) dialog = "";
  }
  // Goods of the library.
  let offered = $state.raw<LibraryGood[] | null>(null), look = $state(""), taken = $state<Record<string, boolean>>({}), failed = $state("");
  async function fromLibrary() { open("library"); taken = {}; look = ""; failed = ""; try { offered ??= await studio.goods(); } catch (x) { failed = String((x as { message?: string }).message ?? x); } }
  const matching = $derived((offered ?? []).filter((x) => `${x.name} ${x.category}`.toLowerCase().includes(look.trim().toLowerCase())));
  function takeGoods() {
    const kind = m!.accepts[0] ?? e.kinds[0]?.id ?? "", have = new Set(m!.goods.map((x) => x.name.toLowerCase()));
    const fresh = (offered ?? []).filter((x) => taken[x.name] && !have.has(x.name.toLowerCase())).map((x): Good => ({ id: newId(), name: x.name, category: x.category, kind, price: x.price ? amountOf(x.price, decimals(kind)) : null, stock: null, kg: x.kg, access: "", note: x.note }));
    if (edit({ goods: [...m!.goods, ...fresh] })) dialog = "";
  }
  // Selling to the market.
  let sale = $state({ seller: "", item: "", quantity: 1, condition: 100 }), price = $state.raw<Line[] | null>([]);
  const wares = $derived(sale.seller && studio.owner(sale.seller) ? studio.owned(studio.owner(sale.seller)!) : []);
  const known = $derived(m?.goods.find((x) => x.name.toLowerCase() === sale.item.trim().toLowerCase()));
  const fair = $derived(m && known ? offer(m, known, sale.quantity, sale.condition) : null);
  function sellIt(lines: Line[] | null) {
    if (!lines) { studio.problems = ["One of the lines is not filled in."]; return; }
    if (studio.settle(sell(e, m!.id, sale.seller, sale.item.trim(), sale.quantity, lines, { date: studio.host.today() }, studio.owned), "Sold.")) dialog = "";
  }
</script>

{#snippet trouble()}{#if studio.problems.length}<div class="alert" role="alert" data-testid="economy-problem">{#each studio.problems as p (p)}<p>{p}</p>{/each}</div>{/if}{/snippet}

<div class="st page stack" data-testid="markets">
  <div class="row"><div><h2 class="big">Marketplace</h2><p class="muted">What can be bought where. Prices and stock are what you enter: a library's goods come with a price only where it states one.</p></div>
    <form class="add push" onsubmit={(ev) => { ev.preventDefault(); if (name.trim()) { const id = newId(); if (studio.change({ markets: [...e.markets, { id, name: name.trim(), place: "", note: "", accepts: [], disrupted: false, states: {}, rate: MERCHANT_RATE, goods: [] }] })) { chosen = id; clear(); } name = ""; } }}><input bind:value={name} aria-label="Name of a new market" placeholder="New market or seller" data-testid="market-name" /><button class="btn" data-testid="market-add"><Plus size={15} aria-hidden="true" /> Add</button></form></div>
  {#if !dialog}{@render trouble()}{/if}
  {#if studio.said}<p class="said row" role="status" data-testid="economy-said"><span>{studio.said}</span>{#if last}<button type="button" class="btn" data-testid="purchase-undo" onclick={takeBack}><Undo2 size={14} aria-hidden="true" /> Take it back</button>{/if}</p>{/if}
  {#if !m}<p class="card muted">No market yet. Name a shop, a port, a caravan or a whole town.</p>
  {:else}
    <div class="row"><select class="pick" aria-label="Market" data-testid="market-pick" value={m.id} onchange={(ev) => { chosen = ev.currentTarget.value; clear(); }}>{#each e.markets as x (x.id)}<option value={x.id}>{x.name}{x.place ? `, ${x.place}` : ""}</option>{/each}</select>
      <input class="find" type="search" bind:value={find} placeholder="Find goods" aria-label="Find goods" />
      <span class="row push"><button type="button" class="btn" data-testid="good-add" onclick={() => article()}><Plus size={15} aria-hidden="true" /> Goods</button><button type="button" class="btn" data-testid="good-library" onclick={fromLibrary}>From the library</button><button type="button" class="btn" data-testid="market-sell" onclick={() => { sale = { seller: "", item: "", quantity: 1, condition: 100 }; price = []; open("sell"); }}>Sell to it</button><button type="button" class="btn icon" title="This market" aria-label="This market" data-testid="market-edit" onclick={() => open("market")}><Settings size={15} aria-hidden="true" /></button></span></div>
    {#if m.note}<p class="muted">{m.note}</p>{/if}
    <div class="two">
      <div class="card stack">
        {#each categories as c (c)}{@const mine = shown.filter((x) => x.category === c)}{#if mine.length}
          <section><div class="row"><h3>{c || "Goods"}</h3>{#if m.disrupted}<select class="state push" aria-label="Supply of {c || "goods"}" data-testid="market-state" value={stateOf(m, c).state} onchange={(ev) => edit({ states: { ...m.states, [c]: ev.currentTarget.value } })}>{#each MARKET_STATES as s (s.state)}<option value={s.state}>{s.state}{s.factor === null ? "" : ` ×${s.factor}`}</option>{/each}</select>{/if}</div>
            <ul class="lines">{#each mine as x (x.id)}<li data-testid="good"><button type="button" class="name" title="Change" onclick={() => article(x)}><strong>{x.name}</strong><small>{[x.stock === null ? "" : `${x.stock} in stock`, x.access && `needs ${x.access}`, x.note].filter(Boolean).join(" · ")}</small></button><span data-testid="good-now">{now(x)}</span><input class="n" type="number" min="0" value={basket[x.id] ?? 0} oninput={(ev) => (basket[x.id] = Math.max(0, Math.floor(ev.currentTarget.valueAsNumber || 0)))} aria-label="How many {x.name}" data-testid="good-count" /></li>{/each}</ul></section>{/if}{/each}
        {#if !m.goods.length}<p class="muted">The shelves are empty. Add goods, or take them from the library.</p>{/if}
      </div>
      <form class="card stack" aria-label="Purchase" onsubmit={(ev) => { ev.preventDefault(); purchase(); }}>
        <h3><ShoppingCart size={14} aria-hidden="true" /> Purchase</h3>
        <label class="field">Buyer<select bind:value={buyer} data-testid="buyer"><option value="">Choose…</option>{#each e.holders as h (h.id)}<option value={h.id}>{h.name}</option>{/each}</select></label>
        {#if !e.holders.length}<p class="muted">Nobody has an account yet. <button type="button" class="link" onclick={go}>Open Finance</button></p>{/if}
        {#if wants.length && q}
          <ul>{#each wants as w (w.good)}<li>{w.quantity} × {m.goods.find((x) => x.id === w.good)?.name}</li>{/each}</ul>
          {#if means !== null}<p>A means rating of {means}: whether this is within reach is the gamemaster's call.</p>{:else if !agreeing && !q.errors.length}<p class="total" data-testid="quote">{show(e, q.kind, q.amount)}</p>{/if}
          {#each q.errors as x (x)}<p class="muted">{x}</p>{/each}
          {#if q.needs.length}<label class="check"><input type="checkbox" bind:checked={access} data-testid="access" /> Settled: {q.needs.join(". ")}</label>{/if}
          {#if means === null}<label class="check"><input type="checkbox" bind:checked={agreeing} onchange={() => (agreed = [])} data-testid="agree" /> Another price, or goods in exchange</label>{/if}
          {#if agreeing}<LineEditor id="agreed" title="Given for it" kinds={e.kinds} goods={studio.owner(buyer) ? studio.owned(studio.owner(buyer)!).map((x) => x.name) : []} onchange={(l) => (agreed = l)} />{/if}
          <button class="btn primary" data-testid="buy" disabled={!buyer}>Buy</button>
        {:else}<p class="muted">Write how many beside the goods.</p>{/if}
      </form>
    </div>
  {/if}
</div>

{#if dialog === "market" && m}
  <Modal title="This market" onClose={() => open("")} width="600px"><div class="st stack">
    <div class="grid"><label class="field">Name<input value={m.name} onchange={(ev) => edit({ name: ev.currentTarget.value.trim() || m.name })} /></label><label class="field">Place<input value={m.place} onchange={(ev) => edit({ place: ev.currentTarget.value.trim() })} /></label></div>
    <label class="field">Note<textarea rows="2" value={m.note} onchange={(ev) => edit({ note: ev.currentTarget.value.trim() })}></textarea></label>
    <div><h3>Takes</h3><div class="chips">{#each e.kinds as k (k.id)}<label class="chip"><input type="checkbox" checked={m.accepts.includes(k.id)} onchange={(ev) => edit({ accepts: ev.currentTarget.checked ? [...m.accepts, k.id] : m.accepts.filter((x) => x !== k.id) })} />{k.name}</label>{/each}</div><small>With none marked it takes any.</small></div>
    <label class="check"><input type="checkbox" checked={m.disrupted} data-testid="market-disrupted" onchange={(ev) => edit({ disrupted: ev.currentTarget.checked })} /> Supply is disrupted here</label>
    <p class="muted">Then each category has a state from Surplus to Unavailable, and its price follows the Foundation's factor for that state. Otherwise prices stay as entered.</p>
    {#if m.disrupted}<label class="field">It pays this percentage of its own price<input type="number" min="0" max="100" value={m.rate} onchange={(ev) => edit({ rate: Math.min(100, Math.max(0, Math.round(ev.currentTarget.valueAsNumber) || 0)) })} /></label>{/if}
    {@render trouble()}
    <div class="row"><button type="button" class="btn danger" onclick={() => { if (studio.change({ markets: e.markets.filter((x) => x.id !== m.id) })) { dialog = ""; clear(); } }}>Remove this market</button><small>What was bought here stays in the record.</small></div>
  </div></Modal>
{:else if dialog === "good"}
  <Modal title={g.id ? "Change goods" : "Add goods"} onClose={() => open("")} width="600px"><form class="st stack" onsubmit={(ev) => { ev.preventDefault(); saveGood(); }}>
    <div class="grid"><label class="field">Name<input bind:value={g.name} data-testid="good-name" /></label><label class="field">Category<input bind:value={g.category} list="categories" data-testid="good-category" /></label><datalist id="categories">{#each categories as c (c)}<option value={c}></option>{/each}</datalist>
      <label class="field">Price<input inputmode="decimal" bind:value={g.price} placeholder="Blank: to be agreed" data-testid="good-price" /></label><label class="field">In<select bind:value={g.kind}>{#each e.kinds as k (k.id)}<option value={k.id}>{k.name}</option>{/each}</select></label>
      <label class="field">In stock<input inputmode="numeric" bind:value={g.stock} placeholder="Blank: not counted" data-testid="good-stock" /></label><label class="field">Weight of one, kg<input inputmode="decimal" bind:value={g.kg} /></label></div>
    <label class="field">What a buyer needs first<input bind:value={g.access} placeholder="A licence, a contact… Blank: nothing" data-testid="good-access" /></label><label class="field">Note<input bind:value={g.note} /></label>
    {@render trouble()}
    <div class="row">{#if g.id}<button type="button" class="btn danger" onclick={() => { if (edit({ goods: m!.goods.filter((x) => x.id !== g.id) })) dialog = ""; }}><Trash2 size={14} aria-hidden="true" /> Remove</button>{/if}<button class="btn primary push" data-testid="good-save">Save</button></div>
  </form></Modal>
{:else if dialog === "library"}
  <Modal title="Goods of the library" onClose={() => open("")} width="760px"><div class="st stack">
    {#if failed}<p class="alert" role="alert">{failed}</p>{:else if !offered}<p class="muted">Looking…</p>{:else if !offered.length}<p class="muted">The open library has no table of goods with weights.</p>{:else}
      <input type="search" bind:value={look} placeholder="Find goods" aria-label="Find goods in the library" data-testid="library-find" />
      <ul class="lines scroll tall">{#each matching.slice(0, 200) as x (x.name)}<li data-testid="library-good"><label class="check grow"><input type="checkbox" bind:checked={taken[x.name]} /><span><strong>{x.name}</strong> <small>{[x.category, x.kg ? `${x.kg} kg` : "", x.price ? `price ${x.price}` : "no single price"].filter(Boolean).join(" · ")}</small></span></label></li>{/each}</ul>
      <div class="row"><small>{matching.length} found{matching.length > 200 ? ", 200 shown" : ""}.</small><button type="button" class="btn primary push" data-testid="library-take" disabled={!Object.values(taken).some(Boolean)} onclick={takeGoods}>Put on the shelves</button></div>{/if}
  </div></Modal>
{:else if dialog === "sell" && m}
  <Modal title="Sell to {m.name}" onClose={() => open("")} width="600px"><form class="st stack" onsubmit={(ev) => { ev.preventDefault(); sellIt(price); }}>
    <div class="grid"><label class="field">Seller<select bind:value={sale.seller}><option value="">Choose…</option>{#each e.holders as h (h.id)}<option value={h.id}>{h.name}</option>{/each}</select></label><label class="field">Goods<select bind:value={sale.item}><option value="">Choose…</option>{#each wares as w (w.name)}<option value={w.name}>{w.name} ({w.quantity})</option>{/each}</select></label><label class="field">How many<input type="number" min="1" bind:value={sale.quantity} /></label>{#if m.disrupted}<label class="field">Condition<select bind:value={sale.condition}>{#each CONDITIONS as [c, n] (c)}<option value={n}>{c}</option>{/each}</select></label>{/if}</div>
    {#if fair !== null && known}<div class="row"><span>By its rate the market offers <strong>{show(e, known.kind, fair)}</strong>.</span><button type="button" class="btn" disabled={!fair || !sale.seller} onclick={() => sellIt([{ kind: known!.kind, amount: fair! }])}>Take it</button></div>{/if}
    <LineEditor id="price" title={fair === null ? "Agreed price" : "Or another price"} kinds={e.kinds} onchange={(l) => (price = l)} />
    {@render trouble()}
    <div class="row"><button class="btn primary push" disabled={!sale.seller || !sale.item || !price?.length}>Sell for this</button></div>
  </form></Modal>
{/if}

<style>
  .page { max-width: 1200px; padding: var(--space-5); }
  .two { display: grid; grid-template-columns: minmax(0, 1fr) minmax(240px, 320px); gap: var(--space-4); align-items: start; }
  .add { display: flex; gap: 6px; } .pick, .state { width: auto !important; max-width: 260px; } .find { width: 180px !important; }
  .lines li { display: flex; align-items: center; gap: 10px; padding: 6px 0; border-top: 1px solid var(--color-line); } .lines small { display: block; } .tall { max-height: 46vh; }
  .name { display: grid; flex: 1; gap: 2px; min-width: 0; border: 0; background: none; color: var(--color-text); font: inherit; text-align: left; cursor: pointer; } .name:hover strong { text-decoration: underline; }
  .n { width: 72px !important; } .grow { flex: 1; min-width: 0; }
  .total { font-size: 1.3rem; font-weight: 700; }
  .said { padding: 8px 12px; border-left: 3px solid var(--accent); background: var(--color-panel); }
  .link { border: 0; background: none; color: var(--accent); font: inherit; text-decoration: underline; cursor: pointer; }
  @media (max-width: 860px) { .two { grid-template-columns: 1fr; } }
</style>
