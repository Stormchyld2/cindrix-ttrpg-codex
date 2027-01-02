/** The Dev Lab engine as the interface sees it. The types mirror `crates/devlab/devlab-workspace` and the crates under it. */
import { invoke, isTauri } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";

export type Json = string | number | boolean | null | Json[] | { [k: string]: Json };
export interface AiSettings { enabled: boolean; url: string; model: string; allow_remote: boolean }
export interface LabSettings { enabled: boolean; ai: AiSettings }
export interface Overview { root: string; notes: number; fingerprint: string; revision: string | null; modules: string[]; available: string[]; authority: string; standing: [string, number][]; sections: number; playable: number; limits: string[]; issues: [string, number][]; notices?: [string, number][]; mechanics: number; material: string }
export interface Issue { kind: string; location: string; detail: string }
export interface RuleSection { path: string; section: string; line: number; authority: string; by: string[] }
export interface BrokenLink { source: string; source_authority: string; line: number; link: string; class: string; candidates: string[] }
export interface NoteItem { id: string; title: string; path: string; standing: string; basis: string; in_force: boolean; partly_withheld: boolean }
export interface Source { path: string; section: string; line: number; authority: string; quote: string }
export interface Param { name: string; default: string | null; choices: string[] }
export interface Mechanic { id: string; title: string; authority: string; needs_target: boolean; params: Param[]; triggers: string[]; sources: Source[]; text: string | null; stopped: string | null }
export interface Sheet { id: string; title: string; values: { [k: string]: Json } }
export interface Mechanics { mechanics: Mechanic[]; sheets: Sheet[]; others: { id: string; title: string; kind: string; text: string | null; sources: Source[] }[] }
export interface Setup { request: { mechanic: string; actor: string; target: string; params: Record<string, string> }; sheets: Record<string, Record<string, Json>> }
export interface Resolution { disposition: string; reason: string; coverage: { rule: string; status: string; reason: string }[]; modifiers: { rule: string; value: number; dropped?: string }[]; roll: number | null; roll_target: number | null; outcome: string | null; success: boolean | null; dice: { dice: string; rolls: number[]; total: number }[]; changes: { who: string; what: string; from: Json; to: Json }[]; gaps: string[]; provenance: { rule: string; path: string; sources?: Source[] }[] }
export interface Share { name: string; success: boolean | null; chance: number; error: number }
export interface Odds { exact: boolean; runs: number; seed: number | null; outcomes: Share[]; success: number; success_error: number; values: { who: string; what: string; mean: number | null; chances: [string, number][] }[]; dice: string[]; roll_target: number | null }
export type Vary = { kind: "sheet"; who: string; what: string; from: number; to: number; step: number } | { kind: "param"; name: string };
export interface Point { at: string; series: string | null; exact: boolean; success: number; error: number; outcomes: Share[]; means: [string, number][]; roll_target: number | null }
export interface Tries { runs: number; seed: number; counts: Record<string, number>; mean: number; error: number; unfinished: number; ends: Record<string, number> }
export interface Batch { runs: number; requested: number; capped_at: number | null; failed: [string, number, number][]; min_turns: number; max_turns: number; turns_std_dev: number; first_seed: number; endings: Record<string, [number, number]>; mean_turns: number; resolved: number; actions: number; findings: [string, string, number, number][] }
export interface Scenario { id: string; title: string; scene: string | null; script: number; player: string | null }
export interface Session { run: string; scenario: string; title: string; scene: string; player: string; seed: number; gm: string; ai: boolean; turn: number; most_turns: number; lines: { turn: number; kind: "player" | "result"; text: string }[]; sheets: Record<string, { [k: string]: Json }>; ending: string | null; stopped: string | null; busy: boolean; script_left: number; /** Goes up with every change of the session. */ change: number }
export interface Run { rules_unchanged?: boolean; name: string; scenario: string; gm: string; seed: number; turns: number; ending: string | null; findings: number; revision: string | null; fingerprint: string }
export interface Match { rule: string; words: string; source: string; not_executable: string | null }
export interface Applicability { conclusion: "unknown" | "mandatory" | "exempt"; mandatory: Match[]; exemption: Match | null; exemption_refused: string | null; unexamined: string[]; similar: string[]; faults: string[]; uncertain: string | null }
export interface Passage { path: string; section: string; authority: string; text: string }
export interface Answer { text: string; cited: number[]; warning: string | null; model: string }
export interface MaterialFile { name: string; text: string; hash: string }

export interface LabClient {
  call<T>(op: string, args?: object): Promise<T>;
  onSession(f: (s: Session) => void): Promise<unknown>;
}
/** Null outside the desktop application, where the engine is not there. */
export function labClient(): LabClient | null {
  if (!isTauri()) return null;
  return {
    call: (op, args = {}) => invoke("dev_lab_call", { op, args }),
    onSession: (f) => listen<Session>("dev-lab-session", (e) => f(e.payload)),
  };
}
export const message = (e: unknown) => String((e as { message?: unknown } | null)?.message ?? e);
export const percent = (p: number) => `${(p * 100).toFixed(p > 0 && p < 0.0995 && p * 1000 % 1 > 1e-9 ? 2 : p * 100 % 1 > 1e-6 ? 1 : 0)}%`;
