<script lang="ts">
  import { Writing } from "@cindrix/studio";
  import { studio } from "../lib/context";
  import { nav } from "../lib/nav.svelte";
  import { printSheet } from "../lib/printSheet";
  import NoProject from "./NoProject.svelte";
</script>

{#if studio.open}{#key studio.open.id}<Writing {studio} print={printSheet} onPage={(path) => { studio.wanted = { path, anchor: null }; nav.go("world"); }} />{/key}{:else}<NoProject />{/if}
