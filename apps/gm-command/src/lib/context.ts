/** The open library, the campaign and the choices that apply to them. */
import { Extensions, WorkContext } from "@cindrix/services";
import { desktopClient, Library } from "@cindrix/library-ui";
import type { Component } from "svelte";

const storage = () => { try { return globalThis.localStorage ?? null; } catch { return null; } };
export const context = new WorkContext(storage());
/** The one Library of this window. It outlives the view, so leaving and coming back keeps the place. */
export const library = new Library(desktopClient(), () => context.modules);
/** Game adapters compiled into this build. */
export const ADAPTERS = ["blackbox"] as const;
export const extensions = new Extensions<Component>(() => ADAPTERS);
