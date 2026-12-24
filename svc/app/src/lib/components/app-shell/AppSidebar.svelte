<script lang="ts">
import Icon from "@iconify/svelte";
import {
    BrandMark,
    Button,
    type ShellLink,
    Sidebar,
    type SidebarCategory,
    SidebarContent,
    SidebarFooter,
    SidebarHeader,
    SidebarNavigation,
    SidebarRail,
    useSidebar,
} from "@lerpz/ui";
import { cn } from "@lerpz/ui/lib/utils";
import { page } from "$app/state";
import { msalStore } from "$lib/auth/msal.svelte.js";
import SidebarChats from "./SidebarChats.svelte";
import UserInfo from "./UserInfo.svelte";

const categories: SidebarCategory[] = [
    {
        label: "Chat",
        icon: "fa6-regular:message",
        href: "/ai/chats",
        items: [
            { label: "New chat", href: "/ai/chats", icon: "fa6-solid:plus" },
            {
                label: "History",
                href: "/ai/chats/history",
                icon: "fa6-solid:clock-rotate-left",
            },
        ],
    },
    {
        label: "Images",
        icon: "fa6-regular:image",
        href: "/ai/images",
        items: [
            { label: "Generate", href: "/ai/images", icon: "fa6-solid:plus" },
            {
                label: "Gallery",
                href: "/ai/images/gallery",
                icon: "fa6-regular:images",
            },
            {
                label: "Analysis",
                href: "/ai/images/analysis",
                icon: "fa6-solid:magnifying-glass",
            },
        ],
    },
    {
        label: "Video",
        icon: "fa6-solid:video",
        href: "/ai/videos",
        items: [
            { label: "Generate", href: "/ai/videos", icon: "fa6-solid:plus" },
            {
                label: "Gallery",
                href: "/ai/videos/gallery",
                icon: "fa6-solid:film",
            },
        ],
    },
    {
        label: "Agents",
        icon: "fa6-solid:robot",
        href: "/ai/agents",
        items: [
            { label: "New agent", href: "/ai/agents", icon: "fa6-solid:plus" },
            {
                label: "Sessions",
                href: "/ai/agents/sessions",
                icon: "fa6-solid:clock-rotate-left",
            },
            {
                label: "Memory",
                href: "/ai/agents/memory",
                icon: "fa6-solid:database",
            },
            {
                label: "Marketplace",
                href: "/ai/agents/marketplace",
                icon: "fa6-solid:store",
            },
        ],
    },
];

const pages: (ShellLink & { role?: string })[] = [
    { label: "Docs", href: "/docs", icon: "fa6-regular:file-lines" },
    {
        label: "Brand centre",
        href: "https://brand.lerpz.com/",
        icon: "fa6-solid:palette",
        external: true,
    },
    { label: "Settings", href: "/settings", icon: "fa6-solid:gear" },
    {
        label: "Admin",
        href: "/admin",
        icon: "fa6-solid:shield-halved",
        role: "Lerpz.Admin",
    },
];

const sidebar = useSidebar();
const resourcesId = $props.id();
let resourcesOpen = $state(false);
const visiblePages = $derived(
    pages.filter((item) => !item.role || msalStore.hasRole(item.role)),
);
</script>

<Sidebar
    collapsible="icon"
    aria-label="Workspace sidebar"
    class="app-sidebar [--sidebar-width-icon:3.25rem] pointer-coarse:[--sidebar-width-icon:4rem]"
    onmouseenter={() => sidebar.setHovered(false)}
    onmouseleave={() => sidebar.setHovered(false)}
>
    <SidebarHeader
        class="border-sidebar-border min-h-14 shrink-0 justify-center overflow-hidden border-b px-2.5 py-2"
    >
        <a
            href="/ai/chats"
            aria-label="Lerpz AI home"
            class="focus-visible:outline-ring inline-flex h-8 w-[calc(var(--sidebar-width)-1.25rem)] shrink-0 items-center rounded-lg px-1 hover:opacity-80 focus-visible:outline-2 focus-visible:-outline-offset-2"
        >
            <BrandMark
                name="Lerpz AI"
                class="shrink-0 whitespace-nowrap [&_[data-slot=brand-name]]:shrink-0 [&>img]:size-6"
            />
        </a>
    </SidebarHeader>

    <SidebarContent class="gap-0 overflow-x-hidden overscroll-contain">
        <SidebarNavigation {categories} currentPath={page.url.pathname} />
        <div
            inert={sidebar.state === "collapsed"}
            aria-hidden={sidebar.state === "collapsed"}
            class="grid grid-rows-[1fr] opacity-100 transition-[grid-template-rows,opacity] duration-200 group-data-[state=collapsed]:grid-rows-[0fr] group-data-[state=collapsed]:opacity-0 motion-reduce:transition-none"
        >
            <div class="min-h-0 overflow-hidden">
                <div
                    class="border-sidebar-border w-[var(--sidebar-width)] border-t px-2 py-4"
                >
                    <SidebarChats />
                </div>
            </div>
        </div>
    </SidebarContent>
    <div class="border-sidebar-border flex shrink-0 border-t">
        <Button
            variant="ghost"
            size="xs"
            class="text-muted-foreground h-6 min-h-6 w-full max-w-none self-stretch rounded-none border-0 p-0"
            aria-label={resourcesOpen ? "Hide resources" : "Show resources"}
            aria-expanded={resourcesOpen}
            aria-controls={resourcesId}
            onclick={() => (resourcesOpen = !resourcesOpen)}
        >
            <Icon
                icon="fa6-solid:caret-up"
                class={cn(
                    "size-3 transition-transform duration-200 motion-reduce:transition-none",
                    resourcesOpen && "rotate-180",
                )}
                aria-hidden="true"
            />
        </Button>
    </div>
    <div
        inert={!resourcesOpen}
        aria-hidden={!resourcesOpen}
        class={cn(
            "grid shrink-0 transition-[grid-template-rows,opacity] duration-200 motion-reduce:transition-none",
            resourcesOpen
                ? "grid-rows-[1fr] opacity-100"
                : "grid-rows-[0fr] opacity-0",
        )}
    >
        <div class="min-h-0 overflow-hidden">
            <nav
                id={resourcesId}
                aria-label="Resources"
                class="px-2.5 pt-1 pb-3"
            >
                <ul class="flex flex-col gap-1">
                    {#each visiblePages as item (item.href)}
                        <li>
                            <a
                                href={item.href}
                                aria-label={item.external
                                    ? `${item.label} (opens in a new tab)`
                                    : item.label}
                                title={item.label}
                                target={item.external ? "_blank" : undefined}
                                rel={item.external
                                    ? "noopener noreferrer"
                                    : undefined}
                                aria-current={page.url.pathname === item.href
                                    ? "page"
                                    : undefined}
                                class="text-muted-foreground hover:bg-sidebar-accent hover:text-sidebar-accent-foreground aria-[current=page]:bg-sidebar-accent aria-[current=page]:text-sidebar-accent-foreground focus-visible:outline-ring flex h-8 w-full items-center overflow-hidden rounded-lg text-xs group-data-[state=collapsed]:w-8 focus-visible:outline-2 focus-visible:-outline-offset-2 pointer-coarse:h-11 pointer-coarse:group-data-[state=collapsed]:w-11"
                            >
                                <span
                                    class="flex h-full w-8 shrink-0 items-center justify-center pointer-coarse:w-11"
                                >
                                    <Icon
                                        icon={item.icon ?? "fa6-regular:file"}
                                        class="size-3"
                                        aria-hidden="true"
                                    />
                                </span>
                                <span
                                    data-sidebar-details
                                    class="w-[calc(var(--sidebar-width)-3.25rem)] shrink-0 pr-4 whitespace-nowrap pointer-coarse:w-[calc(var(--sidebar-width)-4rem)]"
                                >
                                    {item.label}
                                </span>
                            </a>
                        </li>
                    {/each}
                </ul>
            </nav>
        </div>
    </div>
    <SidebarFooter class="border-sidebar-border shrink-0 gap-0 border-t p-0">
        <UserInfo />
    </SidebarFooter>
    <SidebarRail />
</Sidebar>

<style>
:global(.app-sidebar [data-sidebar-details]),
:global(.app-sidebar [data-slot="brand-name"]) {
    opacity: 0;
    transition: opacity 100ms;
}

:global(.app-sidebar[data-state="expanded"] [data-sidebar-details]),
:global(.app-sidebar[data-state="expanded"] [data-slot="brand-name"]) {
    opacity: 1;
    transition-delay: 100ms;
}

@media (prefers-reduced-motion: reduce) {
    :global(.app-sidebar [data-sidebar-details]),
    :global(.app-sidebar [data-slot="brand-name"]) {
        transition: none;
    }
}
</style>
