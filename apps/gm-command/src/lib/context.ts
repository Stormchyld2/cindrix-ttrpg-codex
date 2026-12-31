/** The open library, the campaign and the choices that apply to them. */
import { Extensions, WorkContext } from "@cindrix/services";
import { desktopClient, Library } from "@cindrix/library-ui";
import { DevLab, labClient } from "@cindrix/dev-lab";
import { projectClient, Studio } from "@cindrix/studio";
import { campaign } from "./campaign.svelte";
import { scope, scoped } from "./scope.svelte";
import { readJson, writeJson } from "./storage";
import { ProjectRecords, RULES_KEY } from "./projectRecords.svelte";
import { diceTray } from "@blackbox/dice-tray";
import { Board, startLayout } from "./board.svelte";
import type { Component } from "svelte";

const storage = () => { try { return globalThis.localStorage ?? null; } catch { return null; } };
export const context = new WorkContext(storage());
/** The one Library of this window. It outlives the view, so leaving and coming back keeps the place. */
export const library = new Library(desktopClient(), () => context.modules);
/** The open project folder: its pages, plan and sounds. Lives outside the screens, so sounds play on. */
export const studio = new Studio(projectClient(), desktopClient());
/** The open campaign's sessions, NPCs, maps, notes and characters, kept in its folder. */
export const records = new ProjectRecords(studio.client,
  () => { if (scope.project) context.adopt(campaign.value.id, readJson<{ libraries?: unknown }>(scoped(RULES_KEY))?.libraries); },
  () => context.onChoices!(campaign.value.id, context.choicesOf(campaign.value.id)));
context.onChoices = (id, libraries) => { if (scope.project && id === campaign.value.id) writeJson(scoped(RULES_KEY), { version: 1, libraries }); };
studio.beforeLeaving(() => records.flush());
studio.onOpened((p) => records.open(p));
/** The other workspace. It knows this one only through what its view passes in, and can be switched off. */
export const devLab = new DevLab(labClient());
/** Game adapters compiled into this build. */
export const ADAPTERS = ["blackbox"] as const;
export const extensions = new Extensions<Component>(() => ADAPTERS);

/** Roll logs are files of the open campaign: `Sessions/Roll Logs`. */
diceTray.files = {
  start: (project, title) => studio.client!.in(project, "start_dice_session", { title }),
  append: (project, session, roll) => studio.client!.in(project, "append_roll", { session, roll }),
  read: (project, session) => studio.client!.in(project, "get_dice_session", { session }),
  list: (project) => studio.client!.in(project, "list_dice_sessions"),
};
// A log belongs to one campaign: rolls made in the next one never go into it.
studio.onOpened((p) => { if (diceTray.campaign && diceTray.campaign.projectRoot !== p?.id) { diceTray.endCampaignSession(); diceTray.history.clear(); } });

export const board = new Board(studio, () => startLayout(library.vault?.library?.id ?? "", library.vault?.library?.screen ?? []));
studio.beforeLeaving(() => board.flush());
