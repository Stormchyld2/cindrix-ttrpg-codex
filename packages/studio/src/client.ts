/** Project folders as the interface sees them. The types mirror `crates/codex-projects` and `src-tauri/src/projects.rs`. */
import type { Summary } from "@cindrix/library-ui";
import { invoke, isTauri } from "@tauri-apps/api/core";

export interface KnownProject { id: string; path: string; name: string; project_type: string; description: string | null; modified_at: string; problem: string | null }
export interface OpenProject { id: string; vault: Summary }
export interface Field { key: string; value: unknown }
export interface ProjectDocument { id: string; document_type: string; title: string | null; relative_path: string; body: string; source: string; metadata_yaml: string; metadata: Field[]; source_hash: string }
export interface TemplateField { key: string; label: string; type: string; required: boolean; options: string[] }
export interface Template { id: string; name: string; category: string; scope: string; document_type: string; subtype: string | null; overview_fields: string[]; image_field: string; fields: TemplateField[]; source: string; body: string; relative_path?: string | null }
export interface Templates { templates: Template[]; issues: { relative_path: string; message: string }[]; user_templates_dir: string }
export interface Trashed { entry_id: string; original_path: string; document_id: string; source_hash: string }
export interface Recovery { artifact_path: string; original_path: string | null; kind: string; valid_document: boolean }
export interface CampaignSummary { ruleset: string; edition: string | null; starting_level: string | null; party_name: string | null; expected_players: string | null; play_mode: string; session_schedule: string | null; sessions_planned: number; sessions_logged: number; adventure_records: number; encounters: number; npcs: number; world_entries: number; latest_session_plan: string | null; premise: string; start_date: string; starting_location: string; player_characters: number }
export interface CampaignSettings { title: string; tone: string; gm_name: string; ruleset_name: string; edition: string; starting_level: string; advancement: string; play_mode: string; schedule: string; session_length: string; party_name: string; expected_players: string }

export type Pick = "folder" | "audio" | "import" | "manuscript" | "backup";
export interface ProjectClient {
  /** An operation that is not about one project, such as creating a campaign. */
  call<T>(op: string, args?: object): Promise<T>;
  /** An operation on one project's folder. */
  in<T>(project: string, op: string, args?: object): Promise<T>;
  current(): Promise<{ project: OpenProject | null; problem: string | null }>;
  open(project: string): Promise<OpenProject>;
  close(): Promise<void>;
  /** The system's own dialog. Empty when cancelled. */
  pick(what: Pick): Promise<string[]>;
  audio(project: string, path: string): Promise<ArrayBuffer>;
  picture(project: string, path: string): Promise<ArrayBuffer>;
}

/** Null outside the desktop application, where there is no file access. */
export function projectClient(): ProjectClient | null {
  if (!isTauri()) return null;
  return {
    call: (op, args = {}) => invoke("project_call", { project: null, op, args }),
    in: (project, op, args = {}) => invoke("project_call", { project, op, args }),
    current: () => invoke("project_current"),
    open: (project) => invoke("project_open", { project }),
    close: () => invoke("project_close"),
    pick: (what) => invoke("project_pick", { what }),
    audio: (project, path) => invoke("project_audio", { project, path }),
    picture: (project, path) => invoke("project_picture", { project, path }),
  };
}

export const message = (e: unknown) => String((e as { message?: unknown } | null)?.message ?? e);
