/** The open library, the campaign and the choices that apply to them. */
import { Extensions, WorkContext } from "@cindrix/services";
import { desktopClient, Library } from "@cindrix/library-ui";
import { DevLab, labClient } from "@cindrix/dev-lab";
import { projectClient, Studio } from "@cindrix/studio";
import { CharacterStudio } from "@cindrix/characters";
import { EconomyStudio } from "@cindrix/economy";
import { campaign } from "./campaign.svelte";
import { sessionLog } from "./log.svelte";
import { scope, scoped } from "./scope.svelte";
import { readJson, writeJson } from "./storage";
import { ECONOMY_KEY, PEOPLE_KEY, ProjectRecords, RULES_KEY } from "./projectRecords.svelte";
import { diceTray } from "@blackbox/dice-tray";
import { Board, sheetLayout, startLayout } from "./board.svelte";
import type { Component } from "svelte";

const storage = () => { try { return globalThis.localStorage ?? null; } catch { return null; } };
export const context = new WorkContext(storage());
/** The one Library of this window. It outlives the view, so leaving and coming back keeps the place. */
export const library = new Library(desktopClient(), () => context.modules);
/** The open project folder: its pages, plan and sounds. Lives outside the screens, so sounds play on. */
export const studio = new Studio(projectClient(), desktopClient());
/** The open campaign's sessions, NPCs, maps, notes and characters, kept in its folder. */
export const records = new ProjectRecords(studio.client,
  () => { people.reload(); economy.reload(); if (scope.project) context.adopt(campaign.value.id, readJson<{ libraries?: unknown }>(scoped(RULES_KEY))?.libraries); },
  () => context.onChoices!(campaign.value.id, context.choicesOf(campaign.value.id)));
context.onChoices = (id, libraries) => { if (scope.project && id === campaign.value.id) writeJson(scoped(RULES_KEY), { version: 1, libraries }); };
studio.beforeLeaving(() => sessionLog.flush());
studio.beforeLeaving(() => records.flush());
studio.beforeLeaving(() => people.flush());
studio.onOpened((p) => records.open(p));
/** Whether an optional part of the library is in use. A library without such a part puts nothing in the way. */
const inUse = (what: RegExp) => { const m = library.vault?.library?.modules.filter((x) => what.test(x.title)) ?? []; return !m.length || m.some((x) => context.modules?.includes(x.id)); };
/** Characters made by the open library's own rules and the campaign's additions to them. */
export const people = new CharacterStudio({
  vaults: library.client,
  library: () => { const v = library.vault; return v ? { id: v.id, title: v.title, version: v.library?.declaredVersion ?? v.revision?.slice(0, 8) ?? "" } : null; },
  campaign: () => { const v = studio.documents.vault; return studio.open && v ? { id: v.id, name: studio.current?.name ?? "" } : null; },
  uses: () => ({ species: inUse(/species/i), classes: inUse(/\bclass(es)?\b/i) }),
  files: () => {
    const project = scope.project, client = studio.client;
    if (!project || !client) return null;
    return {
      load: () => client.in(project, "load_characters"),
      save: (input) => client.in(project, "save_character", { input }),
      remove: async (path, hash) => { await client.in(project, "remove_character", { path, hash }); },
      legacy: () => client.in(project, "load_legacy_people"),
      retire: () => client.in(project, "retire_legacy_people"),
    };
  },
  read: () => readJson(scoped(PEOPLE_KEY)),
  write: (list) => writeJson(scoped(PEOPLE_KEY), list),
  loadOptions: () => studio.do("load_options"),
  saveOptions: async (text, hash) => { const h = await studio.do<string>("save_options", { text, hash }); await studio.documents.refresh(); return h; },
});
/** Accounts and markets. What a character carries stays on the character's sheet, and is changed there. */
export const economy = new EconomyStudio({
  vaults: library.client,
  library: () => (library.vault ? { id: library.vault.id } : null),
  read: () => readJson(scoped(ECONOMY_KEY)),
  write: (e) => writeJson(scoped(ECONOMY_KEY), e),
  people: () => people.list,
  carry: (id, changes) => people.carry(id, changes),
  today: () => campaign.value.calendar?.date || "",
});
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

export const board = new Board(studio, startLayout);
/** The library's own reference sheets as columns. */
export const sheets = () => sheetLayout(library.vault?.library?.id ?? "", library.vault?.library?.screen ?? []);
/**
 * Whether the game is played with the Foundation's mechanics: its own library, a game built on it, or a Blackbox campaign.
 * Checks, harm and initiative are worked out only then. Any other game keeps its own procedures, which the program does not guess.
 */
export const onFoundation = () => { const l = library.vault?.library; return campaign.value.game === "blackbox" || !!l && (l.id === "cindrix-foundation" || !!l.foundationVersion || l.game === "foundation"); };
studio.beforeLeaving(() => board.flush());
