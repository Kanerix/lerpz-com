<script lang="ts">
import type { Snippet } from "svelte";
import { cn } from "../../lib/utils.js";
import SkipLink from "../shell/SkipLink.svelte";
import SidebarInset from "../sidebar/SidebarInset.svelte";
import SidebarProvider from "../sidebar/SidebarProvider.svelte";

let {
    sidebar,
    header,
    children,
    contentId = "workspace-content",
    class: className,
}: {
    sidebar: Snippet;
    header: Snippet;
    children: Snippet;
    contentId?: string;
    class?: string;
} = $props();
</script>

<div
    data-slot="workspace-shell"
    class={cn(
        "h-svh min-h-svh w-full overflow-hidden",
        "[&>[data-slot=sidebar-provider]]:h-svh [&>[data-slot=sidebar-provider]]:min-h-svh",
        "[&_[data-slot=sidebar-inset]]:h-svh [&_[data-slot=sidebar-inset]]:min-h-0 [&_[data-slot=sidebar-inset]]:min-w-0 [&_[data-slot=sidebar-inset]]:overflow-hidden",
        className,
    )}
>
    <SkipLink targetId={contentId} />
    <SidebarProvider>
        {@render sidebar()}
        <SidebarInset>
            {@render header()}
            <main
                id={contentId}
                tabindex="-1"
                class="focus-visible:outline-ring relative min-h-0 w-full min-w-0 flex-1 overflow-auto focus-visible:outline-2 focus-visible:-outline-offset-2"
            >
                {@render children()}
            </main>
        </SidebarInset>
    </SidebarProvider>
</div>
