<script lang="ts">
  import { LibraryView } from "@cindrix/library-ui";
  import { ModulesPanel } from "@cindrix/services";
  import { context, library } from "../lib/context";
</script>

{#snippet modules()}<ModulesPanel {context} onChange={() => void library.search()} />{/snippet}
<LibraryView {library} {modules} />
