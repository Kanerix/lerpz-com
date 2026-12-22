<script lang="ts">
import Icon from "@iconify/svelte";
import {
    DropdownMenu,
    DropdownMenuContent,
    DropdownMenuItem,
    DropdownMenuSeparator,
    DropdownMenuTrigger,
    SidebarGroup,
    SidebarGroupContent,
    SidebarGroupLabel,
    SidebarMenu,
    SidebarMenuButton,
    SidebarMenuItem,
    Skeleton,
} from "@lerpz/ui";
import { createQuery, useQueryClient } from "@tanstack/svelte-query";
import { cubicOut } from "svelte/easing";
import { toast } from "svelte-sonner";
import { browser } from "$app/environment";
import { goto } from "$app/navigation";
import { page } from "$app/state";
import { deleteChat, listChats } from "$lib/api/chats/chats.js";
import type { ConversationResponse } from "$lib/api/models";
import { msalStore } from "$lib/auth/msal.svelte.js";
import { showError } from "$lib/components/error-dialog/index.js";
import { ErrorState } from "$lib/components/error-state/index.js";
import { queryKeys } from "$lib/query/keys.js";
import { fade, fly } from "$lib/utils/transitions.js";
import ChatInfoDialog from "./ChatInfoDialog.svelte";

const pathname = $derived(page.url.pathname);

const queryClient = useQueryClient();
const accountKey = $derived(msalStore.accountKey);

const query = createQuery(() => ({
    queryKey: queryKeys.chats.list(accountKey),
    enabled: browser && accountKey !== null,
    queryFn: async ({ signal }: { signal: AbortSignal }) => {
        const response = await listChats({ signal });
        if (response.status !== 200) throw response.data;
        return response.data;
    },
    meta: { skipGlobalErrorDialog: true },
}));

// The conversation shown in the info dialog, and whether it is open.
let infoConversation = $state<ConversationResponse | null>(null);
let infoOpen = $state(false);

// Conversations currently being deleted, so the row can show a spinner and
// ignore repeat clicks.
let pendingIds = $state<string[]>([]);

function openInfo(conv: ConversationResponse) {
    infoConversation = conv;
    infoOpen = true;
}

async function handleDelete(conv: ConversationResponse) {
    const submissionAccount = accountKey;
    if (!submissionAccount || pendingIds.includes(conv.id)) return;

    const listQueryKey = queryKeys.chats.list(submissionAccount);
    const detailQueryKey = queryKeys.chats.detail(submissionAccount, conv.id);
    const isCurrentSubmission = () => submissionAccount === accountKey;
    pendingIds = [...pendingIds, conv.id];
    try {
        const response = await deleteChat(conv.id);
        if (response.status !== 204) throw response.data;
        queryClient.removeQueries({ queryKey: detailQueryKey, exact: true });
        if (!isCurrentSubmission()) return;
        // If the deleted chat is the one being viewed, leave it behind.
        if (pathname === `/ai/chats/${conv.id}`) {
            await goto("/ai/chats");
        }
        toast.success("Chat deleted");
    } catch (err) {
        if (isCurrentSubmission()) showError(err);
    } finally {
        const refetchType = isCurrentSubmission() ? "active" : "none";
        await queryClient.invalidateQueries({
            queryKey: listQueryKey,
            refetchType,
        });
        pendingIds = pendingIds.filter((id) => id !== conv.id);
    }
}

const MAX_CHATS = 10;

type DateGroup = "Today" | "Yesterday" | "A week ago" | "A month ago";
const DATE_GROUP_ORDER: DateGroup[] = [
    "Today",
    "Yesterday",
    "A week ago",
    "A month ago",
];

function getTime(conv: ConversationResponse): number {
    const dateStr = conv.updated_at ?? conv.created_at;
    return dateStr ? new Date(dateStr).getTime() : 0;
}

function getDateGroup(dateStr: string | null | undefined): DateGroup {
    if (!dateStr) return "A month ago";
    const date = new Date(dateStr);
    const now = new Date();
    const startOfToday = new Date(
        now.getFullYear(),
        now.getMonth(),
        now.getDate(),
    );
    const startOfYesterday = new Date(startOfToday);
    startOfYesterday.setDate(startOfYesterday.getDate() - 1);
    const startOfWeek = new Date(startOfToday);
    startOfWeek.setDate(startOfWeek.getDate() - 7);
    if (date >= startOfToday) return "Today";
    if (date >= startOfYesterday) return "Yesterday";
    if (date >= startOfWeek) return "A week ago";
    return "A month ago";
}

const groups = $derived.by(() => {
    const convs = [...(query.data ?? [])]
        .filter((conv) => !conv.archived)
        .sort((a, b) => getTime(b) - getTime(a))
        .slice(0, MAX_CHATS);
    const map = new Map<DateGroup, ConversationResponse[]>();
    for (const conv of convs) {
        const g = getDateGroup(conv.updated_at ?? conv.created_at);
        if (!map.has(g)) map.set(g, []);
        map.get(g)?.push(conv);
    }
    return DATE_GROUP_ORDER.filter((g) => map.has(g)).map(
        (g) => [g, map.get(g) ?? []] as const,
    );
});
</script>

{#if query.isLoading}
    <div out:fade={{ duration: 150 }}>
        <SidebarGroup class="group-data-[state=collapsed]:hidden">
            <SidebarGroupLabel><Skeleton class="h-3 w-12" /></SidebarGroupLabel>
            <SidebarGroupContent class="px-2">
                <div class="space-y-1">
                    {#each [0.88, 0.76, 0.64, 0.52, 0.4, 0.28] as opacity}
                        <Skeleton
                            class="h-8 w-full rounded-md"
                            style="opacity: {opacity}"
                        />
                    {/each}
                </div>
            </SidebarGroupContent>
        </SidebarGroup>
    </div>
{:else if query.isError && !query.data}
    <SidebarGroup class="group-data-[state=collapsed]:hidden">
        <SidebarGroupLabel
            class="text-xs font-medium tracking-[0.12em] text-sidebar-foreground uppercase"
            >Recent chats</SidebarGroupLabel
        >
        <SidebarGroupContent>
            <div in:fade={{ duration: 150 }}>
                <ErrorState
                    compact
                    title="Couldn't load chats"
                    onRetry={() => query.refetch()}
                    retrying={query.isFetching}
                />
            </div>
        </SidebarGroupContent>
    </SidebarGroup>
{:else if (query.data?.length ?? 0) === 0}
    <SidebarGroup class="group-data-[state=collapsed]:hidden">
        <SidebarGroupLabel
            class="text-xs font-medium tracking-[0.12em] text-sidebar-foreground uppercase"
            >Recent chats</SidebarGroupLabel
        >
        <SidebarGroupContent>
            <div class="flex flex-col gap-2 px-2.5 py-4">
                <Icon
                    icon="fa6-regular:message"
                    class="size-5 text-sidebar-foreground/35"
                />
                <p class="text-xs font-medium text-sidebar-foreground">
                    A fresh start.
                </p>
                <p class="text-xs leading-relaxed text-sidebar-foreground">
                    Your conversations will appear here. Start with a new chat.
                </p>
            </div>
        </SidebarGroupContent>
    </SidebarGroup>
{:else}
    {#each groups as [label, items], gi}
        <SidebarGroup class="group-data-[state=collapsed]:hidden">
            <SidebarGroupLabel
                class="px-2.5 text-xs font-medium tracking-[0.1em] text-sidebar-foreground uppercase"
                >{label}</SidebarGroupLabel
            >
            <SidebarGroupContent>
                <SidebarMenu>
                    {#each items as conv, ii (conv.id)}
                        {@const href = `/ai/chats/${conv.id}`}
                        {@const isPending = pendingIds.includes(conv.id)}
                        <SidebarMenuItem>
                            <div
                                in:fly={{
                                    y: 6,
                                    duration: 260,
                                    delay: gi * 70 + ii * 35,
                                    easing: cubicOut,
                                }}
                            >
                                <SidebarMenuButton
                                    {href}
                                    isActive={pathname === href}
                                    aria-current={pathname === href
                                        ? "page"
                                        : undefined}
                                    title={conv.title ?? "Untitled"}
                                    class="h-9 gap-2.5 rounded-lg pr-8 text-xs text-sidebar-foreground data-[active=true]:bg-sidebar-accent data-[active=true]:text-sidebar-accent-foreground data-[active=true]:shadow-[inset_2px_0_0_var(--sidebar-primary)]"
                                >
                                    <Icon
                                        icon="fa6-regular:message"
                                        class="size-3 shrink-0 text-sidebar-foreground/40"
                                    />
                                    <span class="min-w-0 truncate"
                                        >{conv.title ?? "Untitled"}</span
                                    >
                                </SidebarMenuButton>
                            </div>
                            <DropdownMenu
                                side="right"
                                align="start"
                                sideOffset={4}
                            >
                                <DropdownMenuTrigger
                                    data-sidebar="menu-action"
                                    aria-label={`Options for ${conv.title ?? "Untitled chat"}`}
                                    class="chat-options absolute right-1 top-1/2 flex size-7 -translate-y-1/2 items-center justify-center rounded-md text-sidebar-foreground/60 opacity-0 outline-none transition-opacity hover:bg-sidebar-accent hover:text-sidebar-accent-foreground focus-visible:opacity-100 focus-visible:ring-2 focus-visible:ring-sidebar-ring group-focus-within/menu-item:opacity-100 group-hover/menu-item:opacity-100 data-[state=open]:opacity-100"
                                >
                                    {#if isPending}
                                        <Icon
                                            icon="fa6-solid:spinner"
                                            class="size-3.5 animate-spin motion-reduce:animate-none"
                                        />
                                    {:else}
                                        <Icon
                                            icon="fa6-solid:ellipsis"
                                            class="size-3.5"
                                        />
                                    {/if}
                                </DropdownMenuTrigger>
                                <DropdownMenuContent
                                    class="w-44 rounded-xl p-1.5"
                                >
                                    <DropdownMenuItem
                                        value="info"
                                        onclick={() => openInfo(conv)}
                                    >
                                        <Icon icon="fa6-solid:circle-info" />
                                        Info
                                    </DropdownMenuItem>
                                    <DropdownMenuSeparator />
                                    <DropdownMenuItem
                                        value="delete"
                                        disabled={isPending}
                                        onclick={() => handleDelete(conv)}
                                        class="text-destructive focus:text-destructive hover:text-destructive"
                                    >
                                        <Icon icon="fa6-solid:trash" />
                                        Delete
                                    </DropdownMenuItem>
                                </DropdownMenuContent>
                            </DropdownMenu>
                        </SidebarMenuItem>
                    {/each}
                </SidebarMenu>
            </SidebarGroupContent>
        </SidebarGroup>
    {/each}
{/if}

<ChatInfoDialog bind:open={infoOpen} conversation={infoConversation} />

<style>
@media (hover: none) {
    :global(.chat-options) {
        opacity: 1;
    }
}
</style>
