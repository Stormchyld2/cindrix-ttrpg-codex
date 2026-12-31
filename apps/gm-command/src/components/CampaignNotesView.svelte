<script lang="ts">
  import { World } from "@cindrix/studio";
  import { studio } from "../lib/context";
  import { printSheet } from "../lib/printSheet";
  import NoProject from "./NoProject.svelte";
</script>

{#if studio.open}{#key studio.open.id}<World {studio} print={printSheet} focus="Sessions" />{/key}{:else}<NoProject />{/if}
