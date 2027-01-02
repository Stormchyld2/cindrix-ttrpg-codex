/** What changed between two texts, line by line, for reading before an earlier version is brought back. */
export interface DiffLine { kind: "same" | "gone" | "new"; text: string }
const MOST = 4_000_000;
export function diffLines(before: string, after: string): DiffLine[] {
  const a = before.split("\n"), b = after.split("\n");
  let start = 0;
  while (start < a.length && start < b.length && a[start] === b[start]) start++;
  let endA = a.length, endB = b.length;
  while (endA > start && endB > start && a[endA - 1] === b[endB - 1]) { endA--; endB--; }
  const x = a.slice(start, endA), y = b.slice(start, endB);
  const mid: DiffLine[] = [];
  if (x.length * y.length > MOST) { for (const t of x) mid.push({ kind: "gone", text: t }); for (const t of y) mid.push({ kind: "new", text: t }); }
  else {
    const w = y.length + 1, t = new Uint32Array((x.length + 1) * w);
    for (let i = x.length - 1; i >= 0; i--) for (let j = y.length - 1; j >= 0; j--) t[i * w + j] = x[i] === y[j] ? t[(i + 1) * w + j + 1] + 1 : Math.max(t[(i + 1) * w + j], t[i * w + j + 1]);
    let i = 0, j = 0;
    while (i < x.length || j < y.length) {
      if (i < x.length && j < y.length && x[i] === y[j]) { mid.push({ kind: "same", text: x[i] }); i++; j++; }
      else if (i < x.length && (j >= y.length || t[(i + 1) * w + j] >= t[i * w + j + 1])) mid.push({ kind: "gone", text: x[i++] });
      else mid.push({ kind: "new", text: y[j++] });
    }
  }
  const same = (l: string[]): DiffLine[] => l.map((text) => ({ kind: "same", text }));
  return [...same(a.slice(0, start)), ...mid, ...same(a.slice(endA))];
}
/** Leaves out long unchanged stretches, as null. */
export function shorten(lines: DiffLine[], around = 2): (DiffLine | null)[] {
  const near = lines.map((_, i) => lines.slice(Math.max(0, i - around), i + around + 1).some((l) => l.kind !== "same"));
  const out: (DiffLine | null)[] = [];
  lines.forEach((l, i) => { if (near[i]) out.push(l); else if (out.at(-1) !== null) out.push(null); });
  return out;
}
/** A document without its details, which the versions view shows as text only. */
export const bodyOf = (source: string) => source.replace(/^---\r?\n[\s\S]*?\r?\n---\r?\n?/, "");
