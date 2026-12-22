<script lang="ts">
import { WorkspaceShell } from "@lerpz/ui";
import type { Snippet } from "svelte";
import AppSidebar from "./AppSidebar.svelte";
import AppTopbar from "./AppTopbar.svelte";

let { children }: { children: Snippet } = $props();
</script>

<WorkspaceShell
    {children}
    class="[&_[data-slot=shell-header]]:z-10 [&_[data-slot=shell-header]]:min-h-0 [&_[data-slot=shell-header-row]]:min-h-14 [&_[data-slot=shell-header-row]]:px-4 [&_[data-slot=shell-header-row]]:py-1"
>
    {#snippet sidebar()}
        <AppSidebar />
    {/snippet}
    {#snippet header()}
        <AppTopbar />
    {/snippet}
</WorkspaceShell>
