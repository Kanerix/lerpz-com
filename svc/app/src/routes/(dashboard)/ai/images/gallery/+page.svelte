<script lang="ts">
import Icon from "@iconify/svelte";
import {
    Button,
    DropdownMenu,
    DropdownMenuContent,
    DropdownMenuItem,
    DropdownMenuTrigger,
    ScrollArea,
    Skeleton,
} from "@lerpz/ui";
import {
    createInfiniteQuery,
    type InfiniteData,
    useQueryClient,
} from "@tanstack/svelte-query";
import { toast } from "svelte-sonner";
import { browser } from "$app/environment";
import { deleteImage, listImages } from "$lib/api/images/images.js";
import type { ImageItem, ImageListResponse } from "$lib/api/models";
import { msalStore } from "$lib/auth/msal.svelte.js";
import { showError } from "$lib/components/error-dialog/index.js";
import { ErrorState } from "$lib/components/error-state/index.js";
import { queryKeys } from "$lib/query/keys.js";
import { downloadImage } from "$lib/utils/download.js";
import { fade, fly } from "$lib/utils/transitions.js";
import ImageDetailDialog from "./ImageDetailDialog.svelte";

const PAGE_SIZE = 24;

const accountKey = $derived(msalStore.accountKey);
const enabled = $derived(browser && accountKey !== null);
const query = createInfiniteQuery(() => ({
    queryKey: queryKeys.images.list(accountKey, PAGE_SIZE),
    enabled,
    queryFn: async ({
        pageParam,
        signal,
    }: {
        pageParam: string | null;
        signal: AbortSignal;
    }): Promise<ImageListResponse> => {
        const res = await listImages(
            { cursor: pageParam ?? undefined, limit: PAGE_SIZE },
            { signal },
        );
        if (res.status !== 200) {
            throw new Error(`Failed to load images (${res.status})`);
        }
        return res.data;
    },
    initialPageParam: null as string | null,
    getNextPageParam: (lastPage: ImageListResponse) =>
        lastPage.next_cursor ?? undefined,
    meta: { skipGlobalErrorDialog: true },
}));

const images = $derived(query.data?.pages.flatMap((page) => page.items) ?? []);

const queryClient = useQueryClient();

// The image shown in the detail dialog, and whether it's open.
let activeImage = $state<ImageItem | null>(null);
let detailOpen = $state(false);

// Images currently being deleted, so their card can show a spinner and ignore
// repeat clicks while the request is in flight.
let pendingIds = $state<string[]>([]);

$effect(() => {
    void accountKey;
    pendingIds = [];
    activeImage = null;
    detailOpen = false;
});

function openDetail(image: ImageItem) {
    activeImage = image;
    detailOpen = true;
}

// A neighbour picked from inside the dialog rail is already an `ImageItem`, so
// it can become the active image directly.
function selectDetailImage(image: ImageItem) {
    activeImage = image;
}

type ImageListCache =
    ImageListResponse | InfiniteData<ImageListResponse, string | null>;

function updateCachedImageLists(
    account: string,
    updateItems: (items: ImageItem[]) => ImageItem[],
) {
    queryClient.setQueriesData<ImageListCache>(
        { queryKey: queryKeys.images.all(account) },
        (data) => {
            if (!data) return data;
            if ("pages" in data) {
                return {
                    ...data,
                    pages: data.pages.map((page) => ({
                        ...page,
                        items: updateItems(page.items),
                    })),
                };
            }
            return { ...data, items: updateItems(data.items) };
        },
    );
}

async function handleDelete(image: ImageItem) {
    const submissionAccount = accountKey;
    if (!enabled || !submissionAccount || pendingIds.includes(image.id)) return;

    pendingIds = [...pendingIds, image.id];
    try {
        const res = await deleteImage(image.id);
        if (res.status !== 200) throw res.data;

        await queryClient.cancelQueries({
            queryKey: queryKeys.images.all(submissionAccount),
        });
        updateCachedImageLists(submissionAccount, (items) =>
            items.filter((item) => item.id !== image.id),
        );
        if (submissionAccount === accountKey) toast.success("Image deleted");
    } catch (err) {
        if (submissionAccount !== accountKey) {
            await queryClient.invalidateQueries({
                queryKey: queryKeys.images.all(submissionAccount),
                refetchType: "none",
            });
            return;
        }
        showError(err);
    } finally {
        pendingIds = pendingIds.filter((id) => id !== image.id);
    }
}

function applyAnalysis(id: string, title: string, tags: string[]) {
    if (activeImage?.id === id) {
        activeImage = { ...activeImage, title, tags };
    }
}

async function handleDownload(image: ImageItem) {
    const filename = image.format ? `${image.id}.${image.format}` : image.id;
    try {
        await downloadImage(image.url, filename);
    } catch (err) {
        showError(err);
    }
}

// Skeleton placeholders with varied heights so the loading state reads as a
// mixed-ratio grid rather than a uniform block.
const skeletonHeights = [220, 300, 180, 260, 200, 320, 240, 280];
</script>

<ScrollArea class="h-full" orientation="vertical">
    <div class="mx-auto flex w-full max-w-6xl flex-col gap-8 px-4 py-8 sm:px-6">
        <header class="flex flex-wrap items-end justify-between gap-4">
            <div class="flex flex-col gap-1">
                <h1 class="text-2xl font-semibold tracking-tight">
                    Image gallery
                </h1>
                <p class="text-muted-foreground text-sm">
                    Every image you've generated, newest first.
                </p>
            </div>
            {#if images.length > 0}
                <span
                    class="border-border bg-muted/40 text-muted-foreground hidden shrink-0 items-center gap-1.5 rounded-full border px-3 py-1 text-xs font-medium sm:inline-flex"
                >
                    <Icon icon="fa6-solid:images" class="size-3" />
                    {images.length}{query.hasNextPage ? "+" : ""}
                    image{images.length === 1 ? "" : "s"}
                </span>
            {/if}
        </header>

        {#if query.isLoading}
            <div class="columns-1 gap-4 sm:columns-2 lg:columns-3">
                {#each skeletonHeights as height, i (i)}
                    <Skeleton
                        class="mb-4 w-full break-inside-avoid rounded-2xl"
                        style="height: {height}px"
                    />
                {/each}
            </div>
        {:else if query.isError && !query.data}
            <ErrorState
                title="Couldn't load images"
                onRetry={() => query.refetch()}
                retrying={query.isFetching}
            />
        {:else if images.length === 0}
            <div
                class="border-border flex flex-col items-center gap-3 rounded-2xl border border-dashed px-4 py-20 text-center"
            >
                <span
                    class="bg-muted text-muted-foreground/70 flex size-14 items-center justify-center rounded-2xl"
                >
                    <Icon icon="fa6-solid:images" class="size-6" />
                </span>
                <div class="flex flex-col gap-1">
                    <p class="text-base font-medium">No images yet</p>
                    <p class="text-muted-foreground text-sm">
                        Generate an image and it'll show up here.
                    </p>
                </div>
                <Button
                    href="/ai/images"
                    variant="outline"
                    size="sm"
                    class="mt-1"
                >
                    <Icon
                        icon="fa6-solid:wand-magic-sparkles"
                        class="size-3.5"
                    />
                    Create an image
                </Button>
            </div>
        {:else}
            <!-- Multi-column masonry: flexbox would align each row to its tallest
         item and leave gaps under the shorter ones. -->
            <div class="columns-1 gap-4 sm:columns-2 lg:columns-3">
                {#each images as image, i (image.id)}
                    {@const isPending = pendingIds.includes(image.id)}
                    <div
                        class="group relative mb-4 break-inside-avoid"
                        in:fly|global={{
                            y: 16,
                            duration: 350,
                            delay: (i % PAGE_SIZE) * 25,
                        }}
                        out:fade|global={{ duration: 200 }}
                    >
                        <button
                            type="button"
                            onclick={() => openDetail(image)}
                            class="border-border/60 bg-muted/30 group-hover:border-border focus-visible:ring-ring block w-full transform-gpu overflow-hidden rounded-2xl border text-left shadow-sm ring-0 transition-all duration-300 group-hover:-translate-y-1 group-hover:shadow-xl focus-visible:ring-2 focus-visible:ring-offset-2 focus-visible:outline-none"
                            title={image.title ?? image.prompt}
                        >
                            <img
                                src={image.url}
                                alt={image.title ?? image.prompt}
                                loading="lazy"
                                width={image.width}
                                height={image.height}
                                style="aspect-ratio: {image.width} / {image.height}"
                                class="bg-muted/30 w-full object-cover transition-transform duration-500 group-hover:scale-[1.03]"
                            >
                            <div
                                class="pointer-events-none absolute inset-x-0 bottom-0 translate-y-1 bg-linear-to-t from-black/80 via-black/35 to-transparent p-3 pt-8 opacity-0 transition-all duration-300 group-hover:translate-y-0 group-hover:opacity-100"
                            >
                                <p
                                    class="line-clamp-2 text-xs leading-snug text-white/90"
                                >
                                    {image.prompt}
                                </p>
                                <p
                                    class="mt-1 text-[10px] tracking-wide text-white/60 uppercase"
                                >
                                    {image.model}
                                </p>
                            </div>
                        </button>

                        <DropdownMenu align="end" sideOffset={4}>
                            <DropdownMenuTrigger
                                aria-label="Image options"
                                class="focus-visible:ring-ring absolute top-2 left-2 flex size-8 items-center justify-center rounded-lg bg-black/35 text-white opacity-0 backdrop-blur-sm transition-opacity outline-none group-hover:opacity-100 hover:bg-black/55 focus-visible:opacity-100 focus-visible:ring-2 data-[state=open]:opacity-100"
                            >
                                {#if isPending}
                                    <Icon
                                        icon="fa6-solid:spinner"
                                        class="size-3.5 animate-spin"
                                    />
                                {:else}
                                    <Icon
                                        icon="fa6-solid:ellipsis"
                                        class="size-3.5"
                                    />
                                {/if}
                            </DropdownMenuTrigger>
                            <DropdownMenuContent class="w-40">
                                <DropdownMenuItem
                                    value="open"
                                    onclick={() => openDetail(image)}
                                >
                                    <Icon
                                        icon="fa6-solid:up-right-and-down-left-from-center"
                                    />
                                    Open
                                </DropdownMenuItem>
                                <DropdownMenuItem
                                    value="download"
                                    onclick={() => handleDownload(image)}
                                >
                                    <Icon icon="fa6-solid:download" />
                                    Download
                                </DropdownMenuItem>
                                <DropdownMenuItem
                                    value="delete"
                                    disabled={isPending}
                                    onclick={() => handleDelete(image)}
                                    class="text-destructive focus:text-destructive hover:text-destructive"
                                >
                                    <Icon icon="fa6-solid:trash" />
                                    Delete
                                </DropdownMenuItem>
                            </DropdownMenuContent>
                        </DropdownMenu>
                    </div>
                {/each}
            </div>

            {#if query.hasNextPage}
                <div class="flex justify-center">
                    <Button
                        variant="outline"
                        onclick={() => query.fetchNextPage()}
                        disabled={query.isFetchingNextPage}
                    >
                        {#if query.isFetchingNextPage}
                            <Icon
                                icon="fa6-solid:spinner"
                                class="size-4 animate-spin"
                            />
                            Loading…
                        {:else}
                            Load more
                        {/if}
                    </Button>
                </div>
            {/if}
        {/if}
    </div>
</ScrollArea>

<ImageDetailDialog
    bind:open={detailOpen}
    image={activeImage}
    onSelectImage={selectDetailImage}
    onDownload={handleDownload}
    onAnalyzed={applyAnalysis}
/>
