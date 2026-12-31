/** The one Library of this window. It outlives the view, so leaving and coming back keeps the place. */
import { desktopClient, Library } from "@cindrix/library-ui";

export const library = new Library(desktopClient());
