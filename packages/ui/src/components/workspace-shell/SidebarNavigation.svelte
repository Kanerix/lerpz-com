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
const overrides = $state<Record<string, boolean>>({});

function isActive(category: SidebarCategory): boolean {
    return (
        currentPath === category.href ||
        currentPath.startsWith(`${category.href}/`)
    );
}

function isOpen(category: SidebarCategory): boolean {
    return overrides[category.href] ?? isActive(category);
}
</script>

<nav
    aria-label="Workspace"
    class="flex flex-col gap-2 px-3 py-3 group-data-[state=collapsed]:px-px"
>
    <p
        class="px-3 text-xs font-medium text-muted-foreground group-data-[state=collapsed]:hidden"
    >
        Workspace
    </p>
    <ul class="flex flex-col gap-1">
        {#each categories as category, index (category.href)}
            {@const active = isActive(category)}
            {@const open = isOpen(category)}
            <li>
                {#if sidebar.state === "collapsed"}
                    <a
                        href={category.href}
                        aria-label={category.label}
                        title={category.label}
                        aria-current={currentPath === category.href
                            ? "page"
                            : undefined}
                        class={cn(
                            shellNavLinkVariants({ active }),
                            "w-full justify-center px-0",
                        )}
                    >
                        <Icon
                            icon={category.icon}
                            class="size-4 shrink-0"
                            aria-hidden="true"
                        />
                    </a>
                {:else}
                    <button
                        type="button"
                        aria-expanded={open}
                        aria-controls={`${id}-category-${index}`}
                        onclick={() => {
                            overrides[category.href] = !open;
                        }}
                        class={cn(
                            shellNavLinkVariants({ active }),
                            "flex w-full cursor-pointer text-left",
                        )}
                    >
                        <Icon
                            icon={category.icon}
                            class="size-4 shrink-0"
                            aria-hidden="true"
                        />
                        <span class="min-w-0 flex-1 break-words"
                            >{category.label}</span
                        >
                        <Icon
                            icon="fa6-solid:angle-right"
                            class={cn("size-3 shrink-0", open && "rotate-90")}
                            aria-hidden="true"
                        />
                    </button>
                    <div class="pl-5 pt-1" class:hidden={!open}>
                        <ul
                            id={`${id}-category-${index}`}
                            class="flex flex-col gap-1 border-l border-border pl-3"
                        >
                            {#each category.items as item (item.href)}
                                <li>
                                    <ShellNavLink
                                        item={{
                                            ...item,
                                            active: currentPath === item.href,
                                        }}
                                        class="w-full"
                                    />
                                </li>
                            {/each}
                        </ul>
                    </div>
                {/if}
            </li>
        {/each}
    </ul>
</nav>
