import { describe, expect, it } from "vitest";
import { amountOf, balances, buy, type Economy, empty, exchange, goodsOf, nextPeriod, normalize, offer, owing, pay, quote, sell, show, undo } from "./economy";
import { libraryGoods, weight } from "./goods";

const base = (): Economy => ({
  ...empty(), kinds: [{ id: "m", name: "marks", decimals: 2 }, { id: "g", name: "sacks of grain", decimals: 0 }],
  holders: [{ id: "a", name: "Ada", person: "", means: null, note: "" }, { id: "b", name: "Bo", person: "", means: null, note: "" }, { id: "r", name: "Lord Ruun", person: "", means: 4, note: "" }],
  exchanges: [{ id: "0", date: "", a: "a", b: "", gives: [], takes: [{ kind: "m", amount: 2000 }, { item: "Rope", quantity: 2 }], note: "Start" }],
  markets: [{ id: "q", name: "Quay", place: "", note: "", accepts: ["m"], disrupted: false, states: { Food: "Shortage", Arms: "Unavailable" }, rate: 75, goods: [
    { id: "f", name: "Fish", category: "Food", kind: "m", price: 333, stock: 3, kg: 1, access: "", note: "" }, { id: "s", name: "Sword", category: "Arms", kind: "m", price: 100, stock: null, kg: 0, access: "a permit", note: "" }, { id: "l", name: "Boat", category: "", kind: "g", price: null, stock: 1, kg: 0, access: "", note: "" }] }],
});
const ok = (r: ReturnType<typeof exchange>) => { if (!r.ok) throw new Error(r.errors.join()); return r.economy; };
const why = (r: ReturnType<typeof exchange>) => (r.ok ? "" : r.errors.join(" "));

describe("amounts", () => {
  it("reads and shows whole numbers of the smallest unit", () => {
    expect([amountOf("12.5", 2), amountOf("1,000", 2), amountOf("-3", 0), amountOf("1.234", 2), amountOf("x", 2), amountOf("", 2), amountOf(".05", 2), amountOf("99999999999999", 2)]).toEqual([1250, 100000, -3, null, null, null, 5, null]);
    expect([show(base(), "m", 123456), show(base(), "m", -5), show(base(), "g", 7)]).toEqual(["1,234.56 marks", "−0.05 marks", "7 sacks of grain"]);
  });
});
describe("exchanges", () => {
  it("moves both sides once, or changes nothing", () => {
    const e = base();
    // Barter: the two legs need not be worth the same.
    const barter = ok(exchange(e, { date: "", a: "a", b: "b", gives: [{ item: "rope", quantity: 1 }, { kind: "m", amount: 500 }], takes: [], note: "" }));
    expect([balances(barter, "a").m, balances(barter, "b").m, goodsOf(barter, "a"), goodsOf(barter, "b")]).toEqual([1500, 500, [{ name: "Rope", quantity: 1 }], [{ name: "rope", quantity: 1 }]]);
    expect(why(exchange(e, { date: "", a: "a", b: "b", gives: [{ kind: "m", amount: 1500 }, { kind: "m", amount: 501 }], takes: [{ item: "Map", quantity: 1 }], note: "" }))).toBe("Ada has 20.00 marks, not 20.01 marks. Bo has 0 × Map, not 1.");
    expect(why(exchange(e, { date: "", a: "a", b: "a", gives: [], takes: [], note: "" }))).toContain("two different sides");
    expect(why(exchange(e, { date: "", a: "a", b: "", gives: [{ kind: "m", amount: -5 }], takes: [], note: "" }))).toContain("above zero");
    expect(e).toEqual(base());
  });
  it("keeps a means rating and amounts apart", () => {
    expect(why(exchange(base(), { date: "", a: "r", b: "", gives: [{ kind: "m", amount: 1 }], takes: [], note: "" }))).toContain("means rating");
    expect(ok(buy(base(), "q", "r", [{ good: "f", quantity: 1 }], { date: "" })).exchanges.at(-1)).toMatchObject({ gives: [], takes: [{ item: "Fish" }] });
  });
  it("takes an exchange back once, if it still can", () => {
    const e = ok(exchange(base(), { date: "", a: "a", b: "b", gives: [{ kind: "m", amount: 500 }], takes: [], note: "gift" }));
    const id = e.exchanges.at(-1)!.id, back = ok(undo(e, id, ""));
    expect(balances(back, "a").m).toBe(2000);
    expect(why(undo(back, id, ""))).toContain("already");
    const bought = ok(buy(base(), "q", "a", [{ good: "f", quantity: 2 }], { date: "" })), stock = (x: Economy) => x.markets[0].goods.find((g) => g.id === "f")!.stock;
    expect(stock(ok(undo(bought, bought.exchanges.at(-1)!.id, "")))).toBe(stock(base()));
    const spent = ok(exchange(e, { date: "", a: "b", b: "", gives: [{ kind: "m", amount: 400 }], takes: [], note: "" }));
    expect(why(undo(spent, id, ""))).toContain("Bo has 1.00 marks");
  });
});
describe("debts and periods", () => {
  it("counts down what is owed and never past it", () => {
    let e: Economy = { ...base(), debts: [{ id: "d", from: "a", to: "b", kind: "m", amount: 900, due: "", terms: "", date: "" }] };
    e = ok(pay(e, "d", 400, ""));
    expect(owing(e, e.debts[0])).toBe(500);
    expect(why(pay(e, "d", 501, ""))).toContain("5.00 marks is still owed");
    expect(owing(ok(undo(e, e.exchanges.at(-1)!.id, "")), e.debts[0])).toBe(900);
  });
  it("brings in before it pays out, and names what could not be paid", () => {
    const e: Economy = { ...base(), regular: [{ id: "1", holder: "b", name: "Rent", kind: "m", amount: -700 }, { id: "2", holder: "b", name: "Wage", kind: "m", amount: 1000 }, { id: "3", holder: "b", name: "Guild", kind: "m", amount: -400 }] };
    const r = nextPeriod(e, "");
    expect([r.economy.period, r.recorded, balances(r.economy, "b").m, r.unpaid]).toEqual([1, 2, 300, ["Bo, Guild: Bo has 3.00 marks, not 4.00 marks."]]);
  });
});
describe("markets", () => {
  it("asks the listed price, with the state's factor only where the market is disrupted, rounded once", () => {
    const e = base(), m = e.markets[0], bad = { ...m, disrupted: true };
    expect(quote(m, [{ good: "f", quantity: 3 }])).toMatchObject({ amount: 999, errors: [] });
    expect(quote(bad, [{ good: "f", quantity: 3 }]).amount).toBe(1499); // 1498.5; three rounded apart would be 1500.
    expect(quote(bad, [{ good: "s", quantity: 1 }]).errors[0]).toContain("unavailable");
    expect(quote(m, [{ good: "f", quantity: 4 }]).errors).toEqual(["Fish: only 3 in stock."]);
  });
  it("sells once, out of stock and into the buyer's goods", () => {
    const e = ok(buy(base(), "q", "a", [{ good: "f", quantity: 1 }, { good: "f", quantity: 1 }], { date: "" }));
    expect([e.markets[0].goods[0].stock, balances(e, "a").m, goodsOf(e, "a")[1]]).toEqual([1, 1334, { name: "Fish", quantity: 2 }]);
    expect(why(buy(base(), "q", "a", [{ good: "s", quantity: 1 }], { date: "" }))).toContain("a permit");
    expect(buy(base(), "q", "a", [{ good: "s", quantity: 1 }], { date: "", accessMet: true }).ok).toBe(true);
    expect(why(buy(base(), "q", "b", [{ good: "f", quantity: 1 }], { date: "" }))).toContain("Bo has 0.00 marks");
    expect(why(buy(base(), "q", "a", [{ good: "l", quantity: 1 }], { date: "", agreed: [{ kind: "g", amount: 9 }] }))).toContain("does not take sacks of grain");
    expect(buy(base(), "q", "a", [{ good: "l", quantity: 1 }], { date: "", agreed: [{ item: "Rope", quantity: 2 }] }).ok).toBe(true);
  });
  it("offers the merchant's rate only in a disrupted market", () => {
    const m = base().markets[0], g = m.goods[0];
    expect([offer(m, g, 1, 100), offer({ ...m, disrupted: true }, g, 2, 85)]).toEqual([null, 637]); // 333 × 2 × 1.5 × 0.75 × 0.85 = 636.86
    const e = ok(sell(ok(buy(base(), "q", "a", [{ good: "f", quantity: 2 }], { date: "" })), "q", "a", "Fish", 1, [{ kind: "m", amount: 100 }], { date: "" }));
    expect([e.markets[0].goods[0].stock, balances(e, "a").m]).toEqual([2, 1434]);
  });
});
describe("files", () => {
  it("reads back what it writes, and makes the best of a damaged file", () => {
    const e = base();
    expect(normalize(JSON.parse(JSON.stringify(e)))).toEqual(e);
    expect(normalize("x")).toEqual(empty());
    expect(normalize({ exchanges: [{ a: "a", gives: [{ kind: "m", amount: 1.5 }, { kind: "m", amount: 2 }] }], debts: [{ amount: -1 }] })).toMatchObject({ exchanges: [{ gives: [{ kind: "m", amount: 2 }] }], debts: [] });
  });
  it("takes goods from a library's tables, without a price that is no single sum", () => {
    const t = (headers: string, ...rows: string[]) => ({ path: "p", document: "Gear", anchor: "", section: "Tools", line: 1, headers: headers.split("|"), rows: rows.map((r) => r.split("|")), class: {} }) as never;
    expect(weight("1 lb 8 oz")).toBe(0.68);
    expect(libraryGoods([t("ID|Item|Gameplay notes|Weight (lb/oz)|Profile price (slot)", "E1|Radio|short range|12 oz|PS-286"), t("ID|Name|Mass|Reference price", "E2|Hammer|1 kg|$1,015.50", "E3|Knife|1 kg|$8–$25"), t("ID|Item|Use", "E4|Idea|none")])).toMatchObject([{ name: "Radio", kg: 0.34, price: "", note: "short range" }, { name: "Hammer", kg: 1, price: "1015.50" }, { name: "Knife", price: "" }]);
  });
});
