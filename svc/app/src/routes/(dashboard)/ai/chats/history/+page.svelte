<script lang="ts">
import Icon from "@iconify/svelte";
import { Badge, Input, ScrollArea, Skeleton } from "@lerpz/ui";
import { createQuery } from "@tanstack/svelte-query";
import { browser } from "$app/environment";
import { listChats } from "$lib/api/chats/chats.js";
import type { ConversationResponse } from "$lib/api/models";
import { msalStore } from "$lib/auth/msal.svelte.js";
import ChatHistoryTable from "$lib/components/chats/ChatHistoryTable.svelte";
import { ErrorState } from "$lib/components/error-state/index.js";
import { queryKeys } from "$lib/query/keys.js";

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

let search = $state("");
const normalizedSearch = $derived(search.trim().toLowerCase());

function matches(c: ConversationResponse): boolean {
    if (!normalizedSearch) return true;
    const title = (c.title ?? "Untitled").toLowerCase();
    return (
        title.includes(normalizedSearch) ||
        c.model.toLowerCase().includes(normalizedSearch)
    );
}

const allChats = $derived(query.data ?? []);

const activeChats = $derived(allChats.filter((c) => !c.archived && matches(c)));
const archivedChats = $derived(
    allChats.filter((c) => c.archived && matches(c)),
);
</script>

<ScrollArea class="h-full" orientation="vertical">
    <div class="mx-auto flex w-full max-w-5xl flex-col gap-10 px-4 py-8">
        <header
            class="flex flex-col gap-4 sm:flex-row sm:items-end sm:justify-between"
        >
            <div class="flex flex-col gap-1">
                <h1 class="text-2xl font-semibold tracking-tight">
                    Chat history
                </h1>
                <p class="text-sm text-muted-foreground">
                    Browse and manage all of your conversations.
                </p>
            </div>
            <div class="relative w-full sm:max-w-xs">
                <Icon
                    icon="fa6-solid:magnifying-glass"
                    class="pointer-events-none absolute left-3 top-1/2 size-3.5 -translate-y-1/2 text-muted-foreground"
                />
                <Input
                    value={search}
                    oninput={(e) => (search = e.currentTarget.value)}
                    placeholder="Search chats…"
                    aria-label="Search chats"
                    class="pl-9"
                />
            </div>
        </header>

        {#if query.isLoading}
            <div class="flex flex-col gap-2">
                {#each [0, 1, 2, 3, 4, 5] as i (i)}
                    <Skeleton
                        class="h-11 w-full rounded-md"
                        style="opacity: {1 - i * 0.13}"
                    />
                {/each}
            </div>
        {:else if query.isError && !query.data}
            <ErrorState
                title="Couldn't load chats"
                onRetry={() => query.refetch()}
                retrying={query.isFetching}
            />
        {:else}
            <section class="flex flex-col gap-3">
                <div class="flex items-center gap-2">
                    <h2
                        class="text-sm font-semibold uppercase tracking-wide text-muted-foreground"
                    >
                        All chats
                    </h2>
                    <Badge variant="secondary">
                        {activeChats.length}
                    </Badge>
                </div>
                {#if activeChats.length === 0}
                    <p
                        class="rounded-lg border border-dashed border-border px-4 py-10 text-center text-sm text-muted-foreground"
                    >
                        {normalizedSearch
                            ? "No chats match your search."
                            : "No conversations yet. Start a chat to see it here."}
                    </p>
                {:else}
                    <ChatHistoryTable data={activeChats} />
                {/if}
            </section>

            {#if archivedChats.length > 0}
                <section class="flex flex-col gap-3">
                    <div class="flex items-center gap-2">
                        <Icon
                            icon="fa6-solid:box-archive"
                            class="size-3.5 text-muted-foreground"
                        />
                        <h2
                            class="text-sm font-semibold uppercase tracking-wide text-muted-foreground"
                        >
                            Archived
                        </h2>
                        <Badge variant="secondary">
                            {archivedChats.length}
                        </Badge>
                    </div>
                    <ChatHistoryTable data={archivedChats} />
                </section>
            {/if}
        {/if}
    </div>
</ScrollArea>
