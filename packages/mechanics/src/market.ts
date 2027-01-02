/**
 * The state of a disrupted market for one kind of goods, with its price factor
 * (Foundation, Economics and Trade F18C sections 1 and 2; approved working values).
 * It applies only where the gamemaster has declared that market disrupted.
 */
export const MARKET_STATES: { state: string; factor: number | null }[] = [
  { state: "Surplus", factor: 0.75 },
  { state: "Normal", factor: 1 },
  { state: "Limited", factor: 1.25 },
  { state: "Shortage", factor: 1.5 },
  { state: "Critical", factor: 2 },
  { state: "Unavailable", factor: null },
];
