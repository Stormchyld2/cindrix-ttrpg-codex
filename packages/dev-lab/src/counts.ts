/** Summary of how many tries something took, from the count of runs that took each number of tries. */
export interface CountStats { runs: number; mean: number; median: number; modes: number[]; variance: number; stdDev: number; min: number; max: number; p90: number; p99: number }

export function statsOfCounts(counts: Record<string, number>): CountStats | null {
  const rows = Object.entries(counts).map(([k, n]) => [Number(k), n] as const).filter(([k, n]) => Number.isFinite(k) && n > 0).sort((a, b) => a[0] - b[0]);
  const runs = rows.reduce((s, [, n]) => s + n, 0);
  if (!runs) return null;
  const mean = rows.reduce((s, [k, n]) => s + k * n, 0) / runs;
  const variance = rows.reduce((s, [k, n]) => s + (k - mean) ** 2 * n, 0) / runs;
  const at = (share: number) => { let seen = 0; for (const [k, n] of rows) { seen += n; if (seen / runs >= share - 1e-12) return k; } return rows[rows.length - 1][0]; };
  const top = Math.max(...rows.map(([, n]) => n));
  return { runs, mean, median: at(0.5), modes: rows.filter(([, n]) => n === top).map(([k]) => k), variance, stdDev: Math.sqrt(variance), min: rows[0][0], max: rows[rows.length - 1][0], p90: at(0.9), p99: at(0.99) };
}

export function countsCsv(counts: Record<string, number>): string {
  const rows = Object.entries(counts).map(([k, n]) => [Number(k), n] as const).sort((a, b) => a[0] - b[0]);
  const runs = rows.reduce((s, [, n]) => s + n, 0) || 1;
  let acc = 0;
  return ["tries,runs,share,cumulative", ...rows.map(([k, n]) => `${k},${n},${n / runs},${(acc += n) / runs}`)].join("\n") + "\n";
}
