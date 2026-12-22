<script lang="ts">
import Icon from "@iconify/svelte";
import type { Snippet } from "svelte";
import { cn } from "../../lib/utils.js";
import BrandMark from "../brand-mark/BrandMark.svelte";
import Button from "../button/Button.svelte";
import ShellNavLink from "../shell/ShellNavLink.svelte";
import type { ShellLink } from "../shell/shell-types.js";
import {
    shellHeaderRowVariants,
    shellHeaderVariants,
    shellNavLinkVariants,
} from "../shell/shell-variants.js";
import { useSidebar } from "../sidebar/context.svelte.js";
import Sidebar from "../sidebar/Sidebar.svelte";
import SidebarContent from "../sidebar/SidebarContent.svelte";
import SidebarFooter from "../sidebar/SidebarFooter.svelte";
import SidebarHeader from "../sidebar/SidebarHeader.svelte";
import SidebarRail from "../sidebar/SidebarRail.svelte";
import SidebarNavigation from "./SidebarNavigation.svelte";
import type { SidebarCategory } from "./types.js";

let {
    name,
    homeHref,
    logoSrc,
    currentPath,
    navigation,
    secondary = [],
    action,
    recent,
    account,
}: {
    name: string;
    homeHref: string;
    logoSrc?: string;
    currentPath: string;
    navigation: SidebarCategory[];
    secondary?: ShellLink[];
    action?: ShellLink;
    recent?: Snippet;
    account?: Snippet;
} = $props();

const sidebar = useSidebar();
</script>

<Sidebar collapsible="icon" aria-label="Workspace sidebar">
    <SidebarHeader
        class={cn(
            shellHeaderVariants(),
            shellHeaderRowVariants({ variant: "workspace" }),
            "min-h-20 flex-row shrink-0 justify-start group-data-[state=collapsed]:justify-center group-data-[state=collapsed]:px-1.5",
            sidebar.isMobile && "pr-16",
        )}
    >
        <a
            href={homeHref}
            aria-label={`${name} home`}
            class="inline-flex min-h-11 min-w-0 items-center rounded-lg text-foreground hover:opacity-80 focus-visible:outline-2 focus-visible:outline-offset-4 focus-visible:outline-ring group-data-[state=collapsed]:justify-center"
        >
            <BrandMark
                {name}
                {logoSrc}
                class="group-data-[state=collapsed]:[&_[data-slot=brand-name]]:hidden"
            />
        </a>
    </SidebarHeader>
    {#if action}
        <div class="px-3 pt-3 group-data-[state=collapsed]:px-px">
            <Button
                href={action.href}
                variant="outline"
                aria-label={action.label}
                title={action.label}
                target={action.external ? "_blank" : undefined}
                rel={action.external ? "noopener noreferrer" : undefined}
                download={action.download}
                class="min-h-11 w-full gap-2 group-data-[state=collapsed]:px-0"
            >
                {#if action.icon}
                    <Icon
                        icon={action.icon}
                        class="size-4 shrink-0"
                        aria-hidden="true"
                    />
                {/if}
                <span class="group-data-[state=collapsed]:hidden"
                    >{action.label}</span
                >
            </Button>
        </div>
    {/if}
    <SidebarContent class="gap-0 overscroll-contain">
        <SidebarNavigation categories={navigation} {currentPath} />
        {#if recent}
            <div
                class="border-t border-border px-1 py-3 group-data-[state=collapsed]:px-0"
            >
                {@render recent()}
            </div>
        {/if}
    </SidebarContent>
    {#if secondary.length}
        <nav
            aria-label="Resources"
            class="shrink-0 border-t border-border px-3 py-3 group-data-[state=collapsed]:px-px"
        >
            <ul class="flex flex-col gap-1">
                {#each secondary as item (item.href)}
                    <li>
                        {#if sidebar.state === "collapsed"}
                            <a
                                href={item.href}
                                aria-label={item.label}
                                title={item.label}
                                target={item.external ? "_blank" : undefined}
                                rel={item.external
                                    ? "noopener noreferrer"
                                    : undefined}
                                download={item.download}
                                aria-current={currentPath === item.href
                                    ? "page"
                                    : undefined}
                                class={cn(
                                    shellNavLinkVariants({
                                        active:
                                            item.active ??
                                            (currentPath === item.href ||
                                                currentPath.startsWith(
                                                    `${item.href}/`,
                                                )),
                                    }),
                                    "w-full justify-center px-0",
                                )}
                            >
                                {#if item.icon}
                                    <Icon
                                        icon={item.icon}
                                        class="size-4 shrink-0"
                                        aria-hidden="true"
                                    />
                                {:else}
                                    <span class="text-sm"
                                        >{item.label.slice(0, 1)}</span
                                    >
                                {/if}
                                {#if item.external}
                                    <span class="sr-only">
                                        (opens in a new tab)</span
                                    >
                                {/if}
                            </a>
                        {:else}
                            <ShellNavLink {item} {currentPath} class="w-full" />
                        {/if}
                    </li>
                {/each}
            </ul>
        </nav>
    {/if}
    {#if account}
        <SidebarFooter
            class="shrink-0 border-t border-border p-3 group-data-[state=collapsed]:p-0"
        >
            {@render account()}
        </SidebarFooter>
    {/if}
    <SidebarRail />
</Sidebar>
