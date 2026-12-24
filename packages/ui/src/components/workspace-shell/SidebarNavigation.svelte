<script lang="ts">
import Icon from "@iconify/svelte";
import { cn } from "../../lib/utils.js";
import ShellNavLink from "../shell/ShellNavLink.svelte";
import { shellNavLinkVariants } from "../shell/shell-variants.js";
import { useSidebar } from "../sidebar/context.svelte.js";
import type { SidebarCategory } from "./types.js";

let {
    categories,
    currentPath,
}: {
    categories: SidebarCategory[];
    currentPath: string;
} = $props();

const sidebar = useSidebar();
const id = $props.id();
const expanded = $derived(sidebar.state === "expanded");
const overrides = $state<Record<string, boolean>>({});

function isActive(category: SidebarCategory): boolean {
    return (
        currentPath === category.href ||
        currentPath.startsWith(`${category.href}/`)
    );
}

function isOpen(category: SidebarCategory): boolean {
    return overrides[category.href] ?? false;
}

$effect(() => {
    for (const category of categories) {
        if (isActive(category)) {
            overrides[category.href] = true;
        }
    }
});
</script>

<nav
    aria-label="Workspace"
    class="workspace-navigation flex flex-col px-2.5 py-3"
    data-expanded={expanded}
>
    <div
        class="category-heading grid overflow-hidden transition-[grid-template-rows,opacity] duration-200 motion-reduce:transition-none"
        aria-hidden={!expanded}
    >
        <div class="min-h-0 overflow-hidden">
            <p
                class="text-muted-foreground mb-2 px-3 text-xs font-medium whitespace-nowrap"
            >
                Workspace
            </p>
        </div>
    </div>
    <ul class="flex flex-col gap-1">
        {#each categories as category, index (category.href)}
            {@const open = isOpen(category)}
            <li>
                <div
                    class={cn(
                        shellNavLinkVariants(),
                        "category-control relative h-8 min-h-8 w-full gap-0 overflow-hidden p-0 text-xs pointer-coarse:h-11 pointer-coarse:min-h-11",
                    )}
                >
                    <span
                        class="pointer-events-none flex h-full w-8 shrink-0 items-center justify-center pointer-coarse:w-11"
                    >
                        <Icon
                            icon={category.icon}
                            class="size-3"
                            aria-hidden="true"
                        />
                    </span>
                    <div
                        aria-hidden="true"
                        class="category-label pointer-events-none flex h-full shrink-0 items-center gap-2 pr-4"
                    >
                        <span class="min-w-0 flex-1 truncate"
                            >{category.label}</span
                        >
                        <Icon
                            icon="fa6-solid:angle-right"
                            class={cn(
                                "size-3 shrink-0 transition-transform duration-200 motion-reduce:transition-none",
                                open && "rotate-90",
                            )}
                            aria-hidden="true"
                        />
                    </div>
                    {#if expanded}
                        <button
                            type="button"
                            aria-label={category.label}
                            aria-expanded={open}
                            aria-controls={`${id}-category-${index}`}
                            onclick={() => {
                                overrides[category.href] = !open;
                            }}
                            class="focus-visible:outline-ring absolute inset-0 cursor-pointer rounded-lg focus-visible:outline-2 focus-visible:-outline-offset-2"
                        >
                            <span class="sr-only">{category.label}</span>
                        </button>
                    {:else}
                        <a
                            href={category.href}
                            title={category.label}
                            aria-current={currentPath === category.href
                                ? "page"
                                : undefined}
                            class="focus-visible:outline-ring absolute inset-0 rounded-lg focus-visible:outline-2 focus-visible:-outline-offset-2"
                            ><span class="sr-only">{category.label}</span></a
                        >
                    {/if}
                </div>
                <div
                    id={`${id}-category-${index}`}
                    inert={!expanded || !open}
                    aria-hidden={!expanded || !open}
                    class={cn(
                        "grid transition-[grid-template-rows,opacity] duration-200 motion-reduce:transition-none",
                        expanded && open
                            ? "grid-rows-[1fr] opacity-100"
                            : "grid-rows-[0fr] opacity-0",
                    )}
                >
                    <div class="min-h-0 overflow-hidden">
                        <div class="category-pages pt-1 pl-4">
                            <ul
                                class="border-border flex flex-col gap-0.5 border-l pl-2"
                            >
                                {#each category.items as item (item.href)}
                                    <li>
                                        <ShellNavLink
                                            item={{
                                                ...item,
                                                active:
                                                    currentPath === item.href,
                                            }}
                                            class="min-h-8 w-full py-1 text-xs whitespace-nowrap pointer-coarse:min-h-11"
                                        />
                                    </li>
                                {/each}
                            </ul>
                        </div>
                    </div>
                </div>
            </li>
        {/each}
    </ul>
</nav>

<style>
.workspace-navigation {
    transition: padding-inline 200ms;
}

.workspace-navigation[data-expanded="false"] {
    padding-inline: calc((var(--sidebar-width-icon) - 2rem) / 2);
}

.workspace-navigation[data-expanded="false"] .category-control {
    width: 2rem;
}

.category-label {
    width: calc(var(--sidebar-width) - 3.25rem);
    opacity: 0;
    transition: opacity 100ms;
}

[data-expanded="true"] .category-label {
    opacity: 1;
    transition-delay: 100ms;
}

.category-pages {
    width: calc(var(--sidebar-width) - 1.25rem);
}

.category-heading {
    grid-template-rows: 0fr;
    opacity: 0;
}

[data-expanded="true"] .category-heading {
    grid-template-rows: 1fr;
    opacity: 1;
}

@media (pointer: coarse) {
    .workspace-navigation[data-expanded="false"] {
        padding-inline: calc((var(--sidebar-width-icon) - 2.75rem) / 2);
    }

    .workspace-navigation[data-expanded="false"] .category-control {
        width: 2.75rem;
    }

    .category-label {
        width: calc(var(--sidebar-width) - 4rem);
    }
}

@media (prefers-reduced-motion: reduce) {
    .workspace-navigation,
    .category-label {
        transition: none;
    }
}
</style>
