<script lang="ts">
import Icon from "@iconify/svelte";
import type { Snippet } from "svelte";
import { cn } from "../../lib/utils.js";
import { Button } from "../button/index.js";
import { useSidebar } from "./context.svelte.js";

let {
    collapsible = "offcanvas",
    class: className = "",
    children,
    ...rest
}: {
    collapsible?: "offcanvas" | "icon" | "none";
    class?: string;
    children?: Snippet;
    [key: string]: unknown;
} = $props();

const sidebar = useSidebar();
$effect(() => {
    const drawer = sidebar.drawer;
    if (!sidebar.isMobile || !drawer) return;
    if (sidebar.openMobile && !drawer.open) drawer.showModal();
    else if (!sidebar.openMobile && drawer.open) drawer.close();
});

const isIcon = $derived(collapsible === "icon");

// Width reserved in the layout flow. Uses the persistent open state so the
// page content doesn't shift when the sidebar merely expands on hover.
const reservedWidth = $derived(
    isIcon && sidebar.openState === "collapsed"
        ? "var(--sidebar-width-icon)"
        : "var(--sidebar-width)",
);

// Visual width of the panel. Follows the effective state, which includes
// hover-to-expand on desktop.
const visualWidth = $derived(
    isIcon && sidebar.state === "collapsed"
        ? "var(--sidebar-width-icon)"
        : "var(--sidebar-width)",
);

// True while the panel is expanded purely because of hover (persistent state
// is still collapsed). Used to lift the panel above the content as an overlay.
const isHoverExpanded = $derived(
    isIcon && sidebar.openState === "collapsed" && sidebar.state === "expanded",
);

const canHoverExpand = $derived(isIcon && !sidebar.isMobile);

function handleEnter() {
    if (canHoverExpand) sidebar.setHovered(true);
}

function handleLeave() {
    if (canHoverExpand) sidebar.setHovered(false);
}

// Close the mobile drawer when a navigation link inside it is activated.
function handleDrawerClick(event: MouseEvent) {
    if ((event.target as HTMLElement | null)?.closest("a")) {
        sidebar.setOpenMobile(false);
    }
}
</script>

{#if sidebar.isMobile}
    <!-- biome-ignore lint/a11y/useKeyWithClickEvents: delegates link and backdrop clicks; Escape closes the drawer. -->
    <dialog
        bind:this={sidebar.drawer}
        aria-label="Workspace navigation"
        data-slot="sidebar"
        data-state="expanded"
        data-collapsible={collapsible}
        style="width: min(var(--sidebar-width), 100vw);"
        oncancel={(event) => {
            event.preventDefault();
            sidebar.setOpenMobile(false);
        }}
        onclose={() => sidebar.setOpenMobile(false)}
        onclick={(event) => {
            if (event.target !== event.currentTarget) {
                handleDrawerClick(event);
                return;
            }
            const bounds = event.currentTarget.getBoundingClientRect();
            if (
                event.clientX < bounds.left ||
                event.clientX > bounds.right ||
                event.clientY < bounds.top ||
                event.clientY > bounds.bottom
            )
                sidebar.setOpenMobile(false);
            else handleDrawerClick(event);
        }}
        class={cn(
            "sidebar-drawer group fixed inset-y-0 left-0 z-50 m-0 h-svh max-h-none max-w-none flex-col p-0",
            "bg-sidebar text-sidebar-foreground",
            "border-sidebar-border border-0 border-r shadow-xl",
            className,
        )}
        {...rest}
    >
        <Button
            variant="ghost"
            size="icon"
            class="absolute top-4.5 right-5 z-[60] size-11"
            aria-label="Close sidebar"
            onclick={() => sidebar.setOpenMobile(false)}
        >
            <Icon icon="fa6-solid:xmark" class="size-5" aria-hidden="true" />
        </Button>
        {@render children?.()}
    </dialog>
{:else}
    <aside
        data-slot="sidebar"
        data-state={sidebar.state}
        data-collapsible={collapsible}
        style="width: {reservedWidth}; min-width: 0;"
        class={cn(
            "group peer relative block shrink-0 grow-0",
            "sticky top-0 h-svh",
            "text-sidebar-foreground transition-[width] duration-200 motion-reduce:transition-none",
            isHoverExpanded ? "z-40" : "z-20",
            className,
        )}
        onmouseenter={handleEnter}
        onmouseleave={handleLeave}
        {...rest}
    >
        <div
            style="width: {visualWidth};"
            class={cn(
                "bg-sidebar absolute inset-y-0 left-0 flex h-full flex-col overflow-hidden",
                "border-sidebar-border border-r",
                "transition-[width,box-shadow] duration-200 motion-reduce:transition-none",
                isHoverExpanded
                    ? "shadow-[4px_0_24px_-2px_rgba(0,0,0,0.18)]"
                    : "shadow-[1px_0_8px_0_rgba(0,0,0,0.06)]",
            )}
        >
            {@render children?.()}
        </div>
    </aside>
{/if}

<style>
.sidebar-drawer {
    display: none;
    opacity: 0;
    transform: translateX(-100%);
}

.sidebar-drawer[open] {
    display: flex;
    opacity: 1;
    transform: translateX(0);
}

.sidebar-drawer::backdrop {
    background: color-mix(in srgb, var(--overlay) 65%, transparent);
    backdrop-filter: blur(4px);
}

@media (prefers-reduced-motion: no-preference) {
    .sidebar-drawer {
        transition:
            transform var(--duration-normal) var(--ease-out),
            opacity var(--duration-normal),
            display var(--duration-normal) allow-discrete,
            overlay var(--duration-normal) allow-discrete;
    }

    @starting-style {
        .sidebar-drawer[open] {
            opacity: 0;
            transform: translateX(-100%);
        }
    }
}
</style>
