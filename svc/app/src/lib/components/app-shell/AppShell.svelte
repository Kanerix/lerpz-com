<script lang="ts">
import { WorkspaceShell } from "@lerpz/ui";
import type { Snippet } from "svelte";
import AppSidebar from "./AppSidebar.svelte";
import AppTopbar from "./AppTopbar.svelte";

let { children }: { children: Snippet } = $props();
</script>

<WorkspaceShell {children}>
  {#snippet sidebar()}
    <AppSidebar />
  {/snippet}
  {#snippet header()}
    <AppTopbar />
  {/snippet}
</WorkspaceShell>
