<script lang="ts">
import Icon from "@iconify/svelte";
import { ShellAction, WorkspaceTopbar } from "@lerpz/ui";
import { page } from "$app/state";

import NotificationBell from "./NotificationBell.svelte";

const sections = [
    {
        href: "/ai/chats",
        label: "Chat",
        title: "New chat",
        icon: "fa6-regular:message",
    },
    {
        href: "/ai/images",
        label: "Images",
        title: "Image studio",
        icon: "fa6-regular:image",
    },
    {
        href: "/ai/videos",
        label: "Video",
        title: "Video studio",
        icon: "fa6-solid:video",
    },
    {
        href: "/ai/agents",
        label: "Agents",
        title: "Create an agent",
        icon: "fa6-solid:robot",
    },
    {
        href: "/docs",
        label: "Docs",
        title: "Documentation",
        icon: "fa6-regular:file-lines",
    },
    {
        href: "/settings",
        label: "Settings",
        title: "Settings",
        icon: "fa6-solid:gear",
    },
    {
        href: "/admin",
        label: "Admin",
        title: "Administration",
        icon: "fa6-solid:shield-halved",
    },
];

const pathname = $derived(page.url.pathname);
const section = $derived(
    sections.find(
        (item) =>
            pathname === item.href || pathname.startsWith(`${item.href}/`),
    ),
);
const title = $derived.by(() => {
    if (!section) return "Workspace";
    if (pathname === section.href) return section.title;
    const segment = pathname.slice(section.href.length + 1).split("/")[0];
    const titles: Record<string, string> = {
        history: "Chat history",
        gallery: section.label === "Images" ? "Image gallery" : "Video gallery",
        analysis: "Image analysis",
        sessions:
            pathname.split("/").length > 4 ? "Agent session" : "Agent sessions",
        memory: "Agent memory",
        marketplace: "Agent marketplace",
    };
    return (
        titles[segment ?? ""] ??
        (section.label === "Chat"
            ? "Conversation"
            : section.label === "Images"
              ? "Image folder"
              : section.label)
    );
});
</script>

<svelte:head>
    <title>{title} | Lerpz AI</title>
</svelte:head>

<WorkspaceTopbar
    {title}
    breadcrumbs={[
        { label: "Workspace", href: "/ai/chats" },
        ...(section ? [{ label: section.label, href: section.href }] : []),
    ]}
>
    {#snippet actions()}
        <ShellAction href="/ai/chats">
            <Icon icon="fa6-solid:plus" />
            New chat
        </ShellAction>
        <NotificationBell />
    {/snippet}
</WorkspaceTopbar>
