<script lang="ts">
import type { Snippet } from "svelte";
import { cn } from "../../lib/utils.js";

let {
    class: className = "",
    isActive = false,
    href,
    children,
    ...rest
}: {
    class?: string;
    isActive?: boolean;
    href?: string;
    children?: Snippet;
    [key: string]: unknown;
} = $props();

const classes = $derived(
    cn(
        "flex h-7 min-w-0 items-center gap-2 overflow-hidden rounded-lg px-2 text-sm",
        "text-sidebar-foreground ring-sidebar-ring outline-none",
        "cursor-pointer transition-colors focus-visible:ring-2",
        "hover:bg-sidebar-accent hover:text-sidebar-accent-foreground",
        "active:bg-sidebar-accent active:text-sidebar-accent-foreground",
        "disabled:pointer-events-none disabled:opacity-50",
        "aria-disabled:pointer-events-none aria-disabled:opacity-50",
        "data-[active=true]:bg-sidebar-accent data-[active=true]:font-medium",
        "data-[active=true]:text-sidebar-accent-foreground",
        "[&>svg]:text-sidebar-foreground/70 [&>svg]:size-4 [&>svg]:shrink-0",
        "group-data-[state=collapsed]:hidden",
        className,
    ),
);
</script>

{#if href}
    <a
        data-slot="sidebar-menu-sub-button"
        data-sidebar="menu-sub-button"
        data-active={isActive}
        {href}
        class={classes}
        {...rest}
    >
        {@render children?.()}
    </a>
{:else}
    <button
        data-slot="sidebar-menu-sub-button"
        data-sidebar="menu-sub-button"
        data-active={isActive}
        type="button"
        class={classes}
        {...rest}
    >
        {@render children?.()}
    </button>
{/if}
