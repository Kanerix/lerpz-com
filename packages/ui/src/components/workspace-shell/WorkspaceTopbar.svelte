<script lang="ts">
import Icon from "@iconify/svelte";
import type { Snippet } from "svelte";
import ShellHeader from "../shell/ShellHeader.svelte";
import ShellNavLink from "../shell/ShellNavLink.svelte";
import type { ShellLink } from "../shell/shell-types.js";
import ThemeButton from "../shell/ThemeButton.svelte";
import SidebarTrigger from "../sidebar/SidebarTrigger.svelte";

let {
    title,
    breadcrumbs = [],
    actions: headerActions,
}: {
    title: string;
    breadcrumbs?: ShellLink[];
    actions?: Snippet;
} = $props();
</script>

<ShellHeader variant="workspace" class="shrink-0">
    {#snippet leading()}
        <div
            class="flex min-w-0 max-w-full flex-wrap items-center gap-3 sm:gap-4"
        >
            <SidebarTrigger
                class="size-11 shrink-0 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ring"
            />
            <div
                class="flex min-w-0 max-w-full flex-col sm:flex-row sm:items-center sm:gap-3"
            >
                {#if breadcrumbs.length}
                    <nav
                        aria-label="Breadcrumb"
                        class="workspace-breadcrumbs hidden min-w-0 flex-wrap items-center"
                    >
                        {#each breadcrumbs as item, index}
                            {#if index > 0}
                                <Icon
                                    icon="fa6-solid:angle-right"
                                    class="size-3 shrink-0 text-muted-foreground"
                                    aria-hidden="true"
                                />
                            {/if}
                            <ShellNavLink {item} />
                        {/each}
                    </nav>
                {/if}
                <p
                    class="break-words text-sm font-semibold tracking-tight sm:text-base"
                >
                    {title}
                </p>
            </div>
        </div>
    {/snippet}
    {#snippet actions()}
        <div
            class="workspace-actions flex min-w-0 max-w-full flex-wrap items-center gap-2 [&>[data-slot=shell-action]]:hidden"
        >
            {@render headerActions?.()}
            <ThemeButton />
        </div>
    {/snippet}
</ShellHeader>

<style>
@container shell-header (min-width: 50rem) {
    .workspace-breadcrumbs {
        display: flex;
    }

    .workspace-actions :global([data-slot="shell-action"]) {
        display: inline-flex;
    }
}
</style>
