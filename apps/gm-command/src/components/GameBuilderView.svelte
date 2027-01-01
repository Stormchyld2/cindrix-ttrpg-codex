<script lang="ts">
  import { GameBuilder } from "@cindrix/studio";
  import { studio } from "../lib/context";
  import { nav } from "../lib/nav.svelte";
</script>

<GameBuilder {studio} go={(id) => nav.go(id)} />
