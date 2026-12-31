<script lang="ts">
  import { Writing } from "@cindrix/studio";
  import { studio } from "../lib/context";
  import { printSheet } from "../lib/printSheet";
  import NoProject from "./NoProject.svelte";
</script>

{#if studio.open}{#key studio.open.id}<Writing {studio} print={printSheet} />{/key}{:else}<NoProject />{/if}
