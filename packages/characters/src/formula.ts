/**
 * The arithmetic a rules table may state, such as "(STR + CON) ÷ 10, minimum 1" or "floor((2CON+WIL)/3)".
 * It is read here and never run as code: numbers, names, + - × ÷, brackets, and floor, ceil, min and max.
 */
export interface Formula {
  /** The names it needs, such as STR. */
  names: string[];
  unit: string;
  value(of: (name: string) => number): number;
}
type Node = (of: (name: string) => number) => number;
const CALLS: Record<string, (...n: number[]) => number> = { floor: Math.floor, ceil: Math.ceil, min: Math.min, max: Math.max };

/** Null when the text is not arithmetic. `whole` rounds down, which is what a derived statistic does unless it has a unit. */
export function formula(text: string, whole = true): Formula | null {
  let t = text.replace(/[−–]/g, "-").replace(/×/g, "*").replace(/÷/g, "/").trim();
  let least = -Infinity, unit = "";
  t = t.replace(/,\s*minimum\s+(-?\d+(?:\.\d+)?)$/i, (_, n) => { least = Number(n); return ""; });
  t = t.replace(/(\d)\s+(kg|g|lb|m|km|ft)$/, (_, d, u) => { unit = u; return d; });
  const parts = t.match(/\d+(?:\.\d+)?|[A-Za-z]+|[-+*/(),]|\S/g) ?? [];
  const names = new Set<string>();
  let at = 0;
  const take = (x: string) => parts[at] === x && (at++, true);
  const need = (x: string) => { if (!take(x)) throw 0; };
  function atom(): Node {
    const p = parts[at++];
    if (p === undefined) throw 0;
    if (p === "(") { const n = sum(); need(")"); return n; }
    if (p === "-") { const n = atom(); return (of) => -n(of); }
    if (/^\d/.test(p)) {
      const v = Number(p);
      // "2CON" is two times CON.
      if (/^[A-Z]{2,}$/.test(parts[at] ?? "")) { const n = atom(); return (of) => v * n(of); }
      return () => v;
    }
    const call = Object.hasOwn(CALLS, p.toLowerCase()) ? CALLS[p.toLowerCase()] : undefined;
    if (call && take("(")) {
      const list = [sum()];
      while (take(",")) list.push(sum());
      need(")");
      return (of) => call(...list.map((n) => n(of)));
    }
    if (!/^[A-Z]{2,}$/.test(p)) throw 0;
    names.add(p);
    return (of) => of(p);
  }
  function product(): Node {
    let n = atom();
    for (;;) {
      const a = n;
      if (take("*")) { const b = atom(); n = (of) => a(of) * b(of); }
      else if (take("/")) { const b = atom(); n = (of) => a(of) / b(of); }
      else return n;
    }
  }
  function sum(): Node {
    let n = product();
    for (;;) {
      const a = n;
      if (take("+")) { const b = product(); n = (of) => a(of) + b(of); }
      else if (take("-")) { const b = product(); n = (of) => a(of) - b(of); }
      else return n;
    }
  }
  try {
    const n = sum();
    if (at !== parts.length) return null;
    return { names: [...names], unit, value: (of) => { const v = Math.max(least, n(of)); return whole && !unit ? Math.floor(v) : v; } };
  } catch { return null; }
}
