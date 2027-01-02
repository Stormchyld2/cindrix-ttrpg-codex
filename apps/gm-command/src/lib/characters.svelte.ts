import { createCharacterStore } from "@blackbox/sheet-ui";
import { scoped } from "./scope.svelte";

export { INJURIES, blankCharacter, normalizeCharacter, type Character } from "@blackbox/sheet-ui";

export const CHARACTERS_KEY = "blackbox-gm-command:characters";

/** Character sheets saved on this device, separate from the campaign file. */
export const characters = createCharacterStore(() => scoped(CHARACTERS_KEY));
