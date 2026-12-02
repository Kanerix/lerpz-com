<script lang="ts">
import {
    type ShellLink,
    type SidebarCategory,
    WorkspaceSidebar,
} from "@lerpz/ui";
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

const visiblePages = $derived(
    pages.filter((item) => !item.role || msalStore.hasRole(item.role)),
);
</script>

<WorkspaceSidebar
  name="Lerpz AI"
  homeHref="/ai/chats"
  currentPath={page.url.pathname}
  navigation={categories}
  secondary={visiblePages}
  action={{ label: "New chat", href: "/ai/chats", icon: "fa6-solid:plus" }}
>
  {#snippet recent()}
    <SidebarChats />
  {/snippet}
  {#snippet account()}
    <UserInfo />
  {/snippet}
</WorkspaceSidebar>
