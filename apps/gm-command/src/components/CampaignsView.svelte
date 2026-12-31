<script lang="ts">
  import { ProjectsPage } from "@cindrix/studio";
  import { library, studio } from "../lib/context";
  import { nav } from "../lib/nav.svelte";
</script>

<ProjectsPage {studio} edition={library.vault?.library?.declaredVersion ?? ""} go={(id) => nav.go(id)} />
