<script lang="ts">
  import { World } from "@cindrix/studio";
  import { studio } from "../lib/context";
  import NoProject from "./NoProject.svelte";
</script>

{#if studio.open}{#key studio.open.id}<World {studio} focus="Sessions" />{/key}{:else}<NoProject />{/if}
