/**
 * What people in a campaign own, owe and trade.
 *
 * It follows Economics and Trade of the Foundation: a game or campaign names its own ways to pay, there is no exchange rate
 * between them, amounts are whole numbers of the smallest unit, an exchange happens once and as a whole or not at all, and
 * an abstract means rating replaces amounts for a person and never stands beside them. Balances are not stored. They are
 * the sum of the recorded exchanges. Prices, kinds of money and terms come from the gamemaster. None are made up here.
 */
import { MARKET_STATES } from "@cindrix/mechanics";

export const VERSION = 1;
/** Something that is counted to pay with: coins, credit, grain, favours. */
export interface Kind { id: string; name: string; decimals: number }
/** Someone or something that owns. `person` names a character, whose goods stay on the character's own sheet. */
export interface Holder { id: string; name: string; person: string; means: number | null; note: string }
export type Line = { kind: string; amount: number } | { item: string; quantity: number; kg?: number };
/** One completed exchange. An empty side is the world outside the accounts. */
export interface Exchange { id: string; date: string; a: string; b: string; gives: Line[]; takes: Line[]; note: string; debt?: string; period?: number; undoes?: string; /** Where it was bought or sold, so that taking it back puts the shelf right again. */ market?: string }
export interface Debt { id: string; from: string; to: string; kind: string; amount: number; due: string; terms: string; date: string; closed?: string }
/** Comes in, or with a negative amount goes out, once each period. */
export interface Regular { id: string; holder: string; name: string; kind: string; amount: number }
export interface Good { id: string; name: string; category: string; kind: string; price: number | null; stock: number | null; kg: number; access: string; note: string }
export interface Market { id: string; name: string; place: string; note: string; accepts: string[]; disrupted: boolean; states: Record<string, string>; rate: number; goods: Good[] }
export interface Economy { version: number; kinds: Kind[]; holders: Holder[]; exchanges: Exchange[]; debts: Debt[]; regular: Regular[]; periodName: string; period: number; markets: Market[] }

export const newId = () => Math.random().toString(36).slice(2, 10) + Date.now().toString(36);
export const empty = (): Economy => ({ version: VERSION, kinds: [], holders: [], exchanges: [], debts: [], regular: [], periodName: "month", period: 0, markets: [] });
/** The Foundation's abstract wealth, from 0 to 6 (Economics and Trade, section 12). */
export const MEANS = 6;
/** What a disrupted market pays of its own price, and for goods in each condition (F18C section 4). */
export const MERCHANT_RATE = 75;
export const CONDITIONS = [["New", 100], ["Good", 85], ["Fair", 65], ["Poor", 40], ["Damaged but repairable", 20]] as const;
/** Larger sums lose the last unit in a JavaScript number. */
export const MOST = 9_000_000_000_000;

const text = (v: unknown) => (typeof v === "string" ? v : "");
const int = (v: unknown, lo = -MOST, hi = MOST) => (typeof v === "number" && Number.isSafeInteger(v) && v >= lo && v <= hi ? v : null);
const rows = <T>(v: unknown, f: (r: Record<string, unknown>) => T | null): T[] => (Array.isArray(v) ? v.filter((r) => r && typeof r === "object").map((r) => f(r as Record<string, unknown>)).filter((x) => x !== null) : []);
const some = (v: unknown) => (typeof v === "number" && Number.isFinite(v) && v > 0 ? v : 0);
const line = (r: Record<string, unknown>): Line | null => {
  if (typeof r.kind === "string") { const amount = int(r.amount, 1); return amount === null ? null : { kind: r.kind, amount }; }
  const quantity = int(r.quantity, 1);
  return typeof r.item === "string" && quantity !== null ? { item: r.item, quantity, ...(some(r.kg) ? { kg: some(r.kg) } : {}) } : null;
};
export function normalize(v: unknown): Economy {
  const r = (v && typeof v === "object" && !Array.isArray(v) ? v : {}) as Record<string, unknown>;
  const id = (x: Record<string, unknown>) => text(x.id) || newId();
  return {
    version: VERSION, periodName: text(r.periodName) || "month", period: int(r.period, 0) ?? 0,
    kinds: rows(r.kinds, (k) => ({ id: id(k), name: text(k.name), decimals: int(k.decimals, 0, 4) ?? 0 })),
    holders: rows(r.holders, (h) => ({ id: id(h), name: text(h.name), person: text(h.person), means: int(h.means, 0, MEANS), note: text(h.note) })),
    exchanges: rows(r.exchanges, (e) => ({ id: id(e), date: text(e.date), a: text(e.a), b: text(e.b), gives: rows(e.gives, line), takes: rows(e.takes, line), note: text(e.note), ...(e.debt ? { debt: text(e.debt) } : {}), ...(typeof e.period === "number" ? { period: e.period } : {}), ...(e.undoes ? { undoes: text(e.undoes) } : {}), ...(e.market ? { market: text(e.market) } : {}) })),
    debts: rows(r.debts, (d) => { const amount = int(d.amount, 1); return amount === null ? null : { id: id(d), from: text(d.from), to: text(d.to), kind: text(d.kind), amount, due: text(d.due), terms: text(d.terms), date: text(d.date), ...(d.closed ? { closed: text(d.closed) } : {}) }; }),
    regular: rows(r.regular, (x) => { const amount = int(x.amount); return amount ? { id: id(x), holder: text(x.holder), name: text(x.name), kind: text(x.kind), amount } : null; }),
    markets: rows(r.markets, (m) => ({
      id: id(m), name: text(m.name), place: text(m.place), note: text(m.note), accepts: Array.isArray(m.accepts) ? m.accepts.filter((a): a is string => typeof a === "string") : [], disrupted: m.disrupted === true, rate: int(m.rate, 0, 100) ?? MERCHANT_RATE,
      states: m.states && typeof m.states === "object" ? Object.fromEntries(Object.entries(m.states).filter(([, s]) => MARKET_STATES.some((x) => x.state === s))) as Record<string, string> : {},
      goods: rows(m.goods, (g) => ({ id: id(g), name: text(g.name), category: text(g.category), kind: text(g.kind), price: int(g.price, 0), stock: int(g.stock, 0), kg: some(g.kg), access: text(g.access), note: text(g.note) })),
    })),
  };
}

/** "12.50" as 1250 when there are two decimals. Null when it is no such amount. */
export function amountOf(typed: string, decimals: number): number | null {
  const m = /^\s*([+-]?)(\d[\d, ]*)?(?:\.(\d*))?\s*$/.exec(typed);
  if (!m || (!m[2] && !m[3]) || (m[3] ?? "").length > decimals) return null;
  const n = Number(`${(m[2] ?? "0").replace(/[, ]/g, "")}${(m[3] ?? "").padEnd(decimals, "0")}`);
  return Number.isSafeInteger(n) && n <= MOST ? (m[1] === "-" ? -n : n) : null;
}
export function show(e: Pick<Economy, "kinds">, kind: string, amount: number): string {
  const k = e.kinds.find((x) => x.id === kind), d = k?.decimals ?? 0, s = String(Math.abs(amount)).padStart(d + 1, "0");
  const whole = s.slice(0, s.length - d).replace(/\B(?=(\d{3})+$)/g, ",");
  return `${amount < 0 ? "−" : ""}${whole}${d ? `.${s.slice(-d)}` : ""} ${k?.name ?? "(unknown)"}`;
}
export const showLine = (e: Economy, l: Line) => ("kind" in l ? show(e, l.kind, l.amount) : `${l.quantity} × ${l.item}`);
export const nameOf = (e: Economy, id: string) => (id ? (e.holders.find((h) => h.id === id)?.name || "Unnamed") : "Outside");

/** What someone has, by kind. */
export function balances(e: Economy, holder: string): Record<string, number> {
  const out: Record<string, number> = {};
  const add = (lines: Line[], by: number) => { for (const l of lines) if ("kind" in l) out[l.kind] = (out[l.kind] ?? 0) + by * l.amount; };
  for (const x of e.exchanges) { if (x.a === holder) { add(x.gives, -1); add(x.takes, 1); } if (x.b === holder) { add(x.gives, 1); add(x.takes, -1); } }
  return out;
}
const same = (a: string, b: string) => a.trim().toLowerCase() === b.trim().toLowerCase();
/** The goods of someone without a character sheet: what came in less what went out. */
export function goodsOf(e: Economy, holder: string): { name: string; quantity: number }[] {
  const out: { name: string; quantity: number }[] = [];
  const add = (lines: Line[], by: number) => { for (const l of lines) if ("item" in l) { const was = out.find((g) => same(g.name, l.item)); if (was) was.quantity += by * l.quantity; else out.push({ name: l.item, quantity: by * l.quantity }); } };
  for (const x of e.exchanges) { if (x.a === holder) { add(x.gives, -1); add(x.takes, 1); } if (x.b === holder) { add(x.gives, 1); add(x.takes, -1); } }
  return out.filter((g) => g.quantity > 0);
}
export type Owned = (holder: Holder) => { name: string; quantity: number }[];
export type Result<T = object> = { ok: true; economy: Economy } & T | { ok: false; errors: string[] };
const no = (...errors: string[]): { ok: false; errors: string[] } => ({ ok: false, errors });

/** Complete an exchange, or say why not. Nothing is changed unless all of it can be. */
export function exchange(e: Economy, x: Omit<Exchange, "id">, owned: Owned = (h) => goodsOf(e, h.id)): Result<{ done: Exchange }> {
  const errors: string[] = [];
  if (x.a === x.b) errors.push("Choose two different sides.");
  if (!x.gives.length && !x.takes.length) errors.push("Nothing changes hands yet.");
  for (const [id, out, into] of [[x.a, x.gives, x.takes], [x.b, x.takes, x.gives]] as const) {
    if (!id) continue;
    const h = e.holders.find((y) => y.id === id);
    if (!h) { errors.push("One side is no longer in the accounts."); continue; }
    if (h.means !== null && [...out, ...into].some((l) => "kind" in l)) errors.push(`${h.name} has a means rating instead of amounts. Leave the amount out.`);
    const has = balances(e, id), goods = owned(h);
    const sums: Record<string, number> = {}, items: { name: string; quantity: number }[] = [];
    for (const l of out) {
      if ("kind" in l) sums[l.kind] = (sums[l.kind] ?? 0) + l.amount;
      else { const was = items.find((g) => same(g.name, l.item)); if (was) was.quantity += l.quantity; else items.push({ name: l.item, quantity: l.quantity }); }
    }
    if (h.means === null) for (const [k, n] of Object.entries(sums)) if ((has[k] ?? 0) < n) errors.push(`${h.name} has ${show(e, k, has[k] ?? 0)}, not ${show(e, k, n)}.`);
    for (const g of items) { const n = goods.filter((o) => same(o.name, g.name)).reduce((s, o) => s + o.quantity, 0); if (n < g.quantity) errors.push(`${h.name} has ${n} × ${g.name}, not ${g.quantity}.`); }
  }
  for (const l of [...x.gives, ...x.takes]) {
    if ("kind" in l ? !e.kinds.some((k) => k.id === l.kind) : !l.item.trim()) errors.push("kind" in l ? "One of the amounts has no kind." : "One of the goods has no name.");
    if (!(Number.isSafeInteger("kind" in l ? l.amount : l.quantity) && ("kind" in l ? l.amount : l.quantity) > 0)) errors.push("Amounts and quantities are whole numbers above zero.");
  }
  if (errors.length) return no(...new Set(errors));
  const done: Exchange = { ...x, id: newId() };
  return { ok: true, economy: { ...e, exchanges: [...e.exchanges, done] }, done };
}
/** Take an exchange back with another one the other way. Both stay in the record. */
export function undo(e: Economy, id: string, date: string, owned?: Owned) {
  const x = e.exchanges.find((y) => y.id === id);
  if (!x) return no("That exchange is not in the record.");
  if (x.undoes || e.exchanges.some((y) => y.undoes === id)) return no("That was taken back already.");
  const r = exchange(e, { date, a: x.a, b: x.b, gives: x.takes, takes: x.gives, note: `Taken back: ${x.note || "exchange"}`, undoes: id, ...(x.debt ? { debt: x.debt } : {}) }, owned);
  return r.ok && x.market ? { ...r, economy: shelve(r.economy, x.market, x.takes, x.gives) } : r;
}
/** Goods that come to a market and go from it, where it counts them. */
function shelve(e: Economy, market: string, come: Line[], go: Line[]): Economy {
  const sum = (lines: Line[], name: string) => lines.reduce((n, l) => n + ("item" in l && same(l.item, name) ? l.quantity : 0), 0);
  const count = (g: Good) => (g.stock === null ? g : { ...g, stock: Math.max(0, g.stock + sum(come, g.name) - sum(go, g.name)) });
  return { ...e, markets: e.markets.map((m) => (m.id === market ? { ...m, goods: m.goods.map(count) } : m)) };
}

/** What is still to be paid. A payment that was taken back does not count. */
export function owing(e: Economy, d: Debt): number {
  const back = new Set(e.exchanges.map((x) => x.undoes).filter(Boolean));
  const paid = e.exchanges.filter((x) => x.debt === d.id && !x.undoes && !back.has(x.id)).reduce((n, x) => n + x.gives.reduce((s, l) => s + ("kind" in l && l.kind === d.kind ? l.amount : 0), 0), 0);
  return d.amount - paid;
}
export function pay(e: Economy, id: string, amount: number, date: string): Result<{ done: Exchange }> {
  const d = e.debts.find((x) => x.id === id);
  if (!d) return no("That debt is not in the record.");
  const left = owing(e, d);
  if (!(amount > 0) || amount > left) return no(`${show(e, d.kind, left)} is still owed.`);
  return exchange(e, { date, a: d.from, b: d.to, gives: [{ kind: d.kind, amount }], takes: [], note: "Payment of a debt", debt: id });
}

/** One period: first what comes in, then what goes out. What someone cannot pay is named and not recorded. */
export function nextPeriod(e: Economy, date: string): { economy: Economy; unpaid: string[]; recorded: number } {
  const period = e.period + 1, unpaid: string[] = [];
  let now: Economy = { ...e, period }, recorded = 0;
  for (const r of [...e.regular].sort((a, b) => Number(a.amount < 0) - Number(b.amount < 0))) {
    const l: Line[] = [{ kind: r.kind, amount: Math.abs(r.amount) }];
    const done = exchange(now, { date, a: r.holder, b: "", gives: r.amount < 0 ? l : [], takes: r.amount > 0 ? l : [], note: r.name, period });
    if (done.ok) { now = done.economy; recorded++; } else unpaid.push(`${nameOf(e, r.holder)}, ${r.name}: ${done.errors.join(" ")}`);
  }
  return { economy: now, unpaid, recorded };
}

// Markets.
export const stateOf = (m: Market, category: string) => (m.disrupted ? (MARKET_STATES.find((s) => s.state === m.states[category]) ?? MARKET_STATES[1]) : MARKET_STATES[1]);
const halfUp = (n: bigint, d: bigint) => Number((n * 2n + d) / (d * 2n));
export interface Want { good: string; quantity: number }
export interface Quote { kind: string; amount: number; errors: string[]; needs: string[] }
/** The price of the whole purchase, rounded once at the end. An agreed price takes the place of it. */
export function quote(m: Market, wants: Want[]): Quote {
  const errors: string[] = [], needs: string[] = [];
  let sum = 0n, kind: string | null = null;
  for (const w of wants) {
    const g = m.goods.find((x) => x.id === w.good);
    if (!g) { errors.push("Something is no longer sold here."); continue; }
    if (!Number.isSafeInteger(w.quantity) || w.quantity < 1) errors.push(`How many of ${g.name}?`);
    else if (g.stock !== null && g.stock < w.quantity) errors.push(`${g.name}: only ${g.stock} in stock.`);
    const s = stateOf(m, g.category);
    if (s.factor === null) errors.push(`${g.name} is not to be had: ${g.category || "these goods"} are unavailable here.`);
    if (g.access) needs.push(`${g.name}: ${g.access}`);
    if (g.price === null) errors.push(`${g.name} has no price. Agree on one.`);
    else if (kind !== null && kind !== g.kind) errors.push("The prices are in different kinds of payment. Agree on a price for all of it, or buy them apart.");
    else if (s.factor !== null && Number.isSafeInteger(w.quantity) && w.quantity > 0) { kind = g.kind; sum += BigInt(g.price) * BigInt(w.quantity) * BigInt(Math.round(s.factor * 100)); }
  }
  return { kind: kind ?? "", amount: halfUp(sum, 100n), errors: [...new Set(errors)], needs };
}
/** Buy goods for the quoted price, or for what was agreed instead: another sum, goods, or both. */
export function buy(e: Economy, marketId: string, buyer: string, wants: Want[], o: { date: string; agreed?: Line[]; accessMet?: boolean; note?: string }, owned?: Owned): Result<{ done: Exchange }> {
  const m = e.markets.find((x) => x.id === marketId);
  if (!m) return no("That market is not in the record.");
  const merged = [...wants.reduce((all, w) => all.set(w.good, (all.get(w.good) ?? 0) + w.quantity), new Map<string, number>())].map(([good, quantity]) => ({ good, quantity }));
  if (!merged.length) return no("Nothing is chosen yet.");
  const h = e.holders.find((x) => x.id === buyer);
  if (!h) return no("Choose who buys.");
  const q = quote(m, merged);
  // With a price agreed, or a means rating, only the price itself is settled; stock and supply still count.
  const free = o.agreed || h.means !== null;
  const errors = q.errors.filter((x) => !(free && /has no price|different kinds/.test(x)));
  if (q.needs.length && !o.accessMet) errors.push(`First settle access. ${q.needs.join(". ")}.`);
  const gives: Line[] = o.agreed ?? (h.means !== null || !q.amount ? [] : [{ kind: q.kind, amount: q.amount }]);
  for (const l of gives) if ("kind" in l && m.accepts.length && !m.accepts.includes(l.kind)) errors.push(`${m.name} does not take ${e.kinds.find((k) => k.id === l.kind)?.name ?? "that"}.`);
  if (errors.length) return no(...errors);
  const takes: Line[] = merged.map((w) => { const g = m.goods.find((x) => x.id === w.good)!; return { item: g.name, quantity: w.quantity, ...(g.kg ? { kg: g.kg } : {}) }; });
  const r = exchange(e, { date: o.date, a: buyer, b: "", gives, takes, note: o.note || `Bought at ${m.name}`, market: m.id }, owned);
  if (!r.ok) return r;
  return { ...r, economy: shelve(r.economy, marketId, gives, takes) };
}
/** What a disrupted market offers by its rate. Elsewhere, and whenever both agree, the two sides name a price. */
export function offer(m: Market, good: Good, quantity: number, condition: number): number | null {
  const f = stateOf(m, good.category).factor;
  if (!m.disrupted || f === null || good.price === null || !Number.isSafeInteger(quantity) || quantity < 1) return null;
  return halfUp(BigInt(good.price) * BigInt(quantity) * BigInt(Math.round(f * 100)) * BigInt(m.rate) * BigInt(condition), 1_000_000n);
}
export function sell(e: Economy, marketId: string, seller: string, item: string, quantity: number, price: Line[], o: { date: string; note?: string }, owned?: Owned): Result<{ done: Exchange }> {
  const m = e.markets.find((x) => x.id === marketId);
  if (!m) return no("That market is not in the record.");
  if (!seller) return no("Choose who sells.");
  const r = exchange(e, { date: o.date, a: seller, b: "", gives: [{ item, quantity }], takes: price, note: o.note || `Sold at ${m.name}`, market: m.id }, owned);
  if (!r.ok) return r;
  return { ...r, economy: shelve(r.economy, marketId, [{ item, quantity }], price) };
}

/** What stands in the way of taking a kind of payment or an owner off the books. */
export const usesKind = (e: Economy, id: string) => e.exchanges.some((x) => [...x.gives, ...x.takes].some((l) => "kind" in l && l.kind === id)) || e.debts.some((d) => d.kind === id) || e.regular.some((r) => r.kind === id) || e.markets.some((m) => m.goods.some((g) => g.kind === id));
export const usesHolder = (e: Economy, id: string) => e.exchanges.some((x) => x.a === id || x.b === id) || e.debts.some((d) => d.from === id || d.to === id) || e.regular.some((r) => r.holder === id);
