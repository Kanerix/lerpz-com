<script lang="ts">
import Icon from "@iconify/svelte";
import {
    Badge,
    Button,
    Dialog,
    DialogBackdrop,
    DialogClose,
    DialogContent,
    DialogPositioner,
    DialogTitle,
    ScrollArea,
    Skeleton,
} from "@lerpz/ui";
import { createQuery } from "@tanstack/svelte-query";
import { browser } from "$app/environment";
import type { VideoItem, VideoListResponse } from "$lib/api/models";
import { listVideos } from "$lib/api/videos/videos.js";
import { msalStore } from "$lib/auth/msal.svelte.js";
import { queryKeys } from "$lib/query/keys.js";
import { formatDate, formatDuration } from "$lib/utils/format.js";
import { fade, fly } from "$lib/utils/transitions.js";

// Number of surrounding videos to load for the "more videos" rail. Kept small
// so the dialog stays focused on the selected video.
const NEARBY_LIMIT = 6;

let {
    open = $bindable(false),
    video = null,
    onSelectVideo,
    onDownload,
    onOpenChange,
}: {
    /** Controls visibility of the dialog. Bindable. */
    open?: boolean;
    /** The video whose details are displayed. */
    video?: VideoItem | null;
    /** Called when a surrounding video is clicked, to swap the active video. */
    onSelectVideo?: (video: VideoItem) => void;
    /** Download the given video. */
    onDownload?: (video: VideoItem) => void;
    /** Called whenever the open state changes (backdrop click, Escape, …). */
    onOpenChange?: (open: boolean) => void;
} = $props();

// Surrounding videos: everything older than the current one, using its ID as
// the pagination cursor.
const accountKey = $derived(msalStore.accountKey);
const enabled = $derived(browser && accountKey !== null && video !== null);
const nearbyQuery = createQuery(() => ({
    queryKey: queryKeys.videos.nearby(accountKey, video?.id, NEARBY_LIMIT),
    enabled,
    queryFn: async ({
        signal,
    }: {
        signal: AbortSignal;
    }): Promise<VideoListResponse> => {
        const res = await listVideos(
            { cursor: video?.id, limit: NEARBY_LIMIT },
            { signal },
        );
        if (res.status !== 200) throw res.data;
        return res.data;
    },
}));

const nearbyVideos = $derived(nearbyQuery.data?.items ?? []);

const detailRows = $derived(
    video
        ? [
              { label: "Model", value: video.model, badge: true },
              {
                  label: "Dimensions",
                  value: `${video.width} × ${video.height}`,
                  badge: false,
              },
              {
                  label: "Duration",
                  value: formatDuration(video.duration),
                  badge: false,
              },
              {
                  label: "Format",
                  value: video.format.toUpperCase(),
                  badge: false,
              },
              {
                  label: "Created",
                  value: formatDate(video.created_at),
                  badge: false,
              },
          ]
        : [],
);

function hoverPlay(event: Event) {
    const el = event.currentTarget as HTMLVideoElement;
    el.play?.().catch(() => {});
}

function hoverPause(event: Event) {
    const el = event.currentTarget as HTMLVideoElement;
    el.pause();
    el.currentTime = 0;
}

function handleOpenChange(details: { open: boolean }) {
    open = details.open;
    onOpenChange?.(details.open);
}
</script>

<Dialog bind:open onOpenChange={handleOpenChange}>
    <DialogBackdrop />
    <DialogPositioner>
        <DialogContent class="max-h-[88vh] w-full max-w-6xl overflow-y-auto">
            {#if video}
                <div class="flex min-w-0 flex-col md:flex-row">
                    <!-- Video -->
                    <div
                        class="from-muted/30 to-muted/60 relative flex min-h-64 flex-1 items-center justify-center overflow-hidden bg-linear-to-b p-4"
                    >
                        {#key video.id}
                            <!-- svelte-ignore a11y_media_has_caption -->
                            <!-- biome-ignore lint/a11y/useMediaCaption: AI-generated videos do not include caption tracks. -->
                            <video
                                src={video.url}
                                controls
                                autoplay
                                loop
                                class="max-h-[80vh] w-auto max-w-full rounded-xl object-contain shadow-2xl"
                                in:fly|global={{ y: 12, duration: 400 }}
                            ></video>
                        {/key}
                    </div>

                    <!-- Metadata -->
                    <div
                        class="flex w-full flex-col border-t md:w-80 md:shrink-0 md:border-t-0 md:border-l"
                    >
                        <div
                            class="flex items-start gap-3 p-5 pb-3"
                            in:fly|global={{ y: -8, duration: 300 }}
                        >
                            <div class="min-w-0 flex-1 space-y-1">
                                {#key video.title}
                                    <div in:fade|global={{ duration: 250 }}>
                                        <DialogTitle
                                            class="text-base break-words"
                                        >
                                            {video.title || "Untitled"}
                                        </DialogTitle>
                                    </div>
                                {/key}
                                <p class="text-muted-foreground text-xs">
                                    Video details
                                </p>
                            </div>
                            <DialogClose
                                aria-label="Close"
                                class="text-muted-foreground hover:bg-muted hover:text-foreground -mt-1 -mr-1 flex size-8 shrink-0 items-center justify-center rounded-full transition-colors pointer-coarse:size-11"
                            >
                                <Icon icon="fa6-solid:xmark" class="size-4" />
                            </DialogClose>
                        </div>

                        {#key video.id}
                            <!-- Prompt fills the leftover space and scrolls on its own. -->
                            <div
                                class="flex min-h-0 flex-1 flex-col gap-1.5 px-5"
                                in:fly|global={{
                                    y: 8,
                                    duration: 300,
                                    delay: 40,
                                }}
                            >
                                <span
                                    class="text-muted-foreground text-xs font-medium"
                                >
                                    Prompt
                                </span>
                                <div class="max-h-48 overflow-y-auto">
                                    <p
                                        class="pr-3 pb-1 text-sm leading-relaxed break-words"
                                    >
                                        {video.prompt}
                                    </p>
                                </div>
                            </div>

                            <!-- Metadata takes exactly the space it needs. -->
                            <dl
                                class="shrink-0 space-y-4 px-5 pt-4 pb-5 text-sm"
                            >
                                {#each detailRows as row, i (row.label)}
                                    <div
                                        class="flex items-center justify-between gap-4"
                                        in:fly|global={{
                                            y: 8,
                                            duration: 300,
                                            delay: 80 + i * 40,
                                        }}
                                    >
                                        <dt class="text-muted-foreground">
                                            {row.label}
                                        </dt>
                                        <dd class="min-w-0">
                                            {#if row.badge}
                                                <Badge
                                                    variant="secondary"
                                                    class="max-w-full truncate"
                                                >
                                                    {row.value}
                                                </Badge>
                                            {:else}
                                                <span class="font-medium"
                                                    >{row.value}</span
                                                >
                                            {/if}
                                        </dd>
                                    </div>
                                {/each}
                            </dl>
                        {/key}

                        {#if onDownload}
                            <div
                                class="flex flex-col gap-2 border-t p-5"
                                in:fly|global={{
                                    y: 8,
                                    duration: 300,
                                    delay: 120,
                                }}
                            >
                                <Button
                                    variant="outline"
                                    onclick={() => onDownload?.(video)}
                                >
                                    <Icon
                                        icon="fa6-solid:download"
                                        class="size-4"
                                    />
                                    Download
                                </Button>
                            </div>
                        {/if}
                    </div>

                    <!-- Surrounding videos -->
                    <div
                        class="hidden w-48 shrink-0 flex-col overflow-hidden border-l lg:flex"
                    >
                        <p
                            class="text-muted-foreground px-4 pt-4 pb-2 text-xs font-medium"
                        >
                            More videos
                        </p>
                        <ScrollArea orientation="vertical" class="flex-1">
                            <div class="flex flex-col gap-2 px-4 pb-4">
                                {#if nearbyQuery.isLoading}
                                    {#each Array(NEARBY_LIMIT) as _, i (i)}
                                        <Skeleton
                                            class="aspect-video w-full rounded-lg"
                                        />
                                    {/each}
                                {:else if nearbyQuery.isError}
                                    <p class="text-destructive text-xs">
                                        Failed to load more videos.
                                    </p>
                                {:else if nearbyVideos.length === 0}
                                    <p class="text-muted-foreground text-xs">
                                        No more videos to show.
                                    </p>
                                {:else}
                                    {#each nearbyVideos as item, i (item.id)}
                                        <button
                                            type="button"
                                            onclick={() =>
                                                onSelectVideo?.(item)}
                                            title={item.title ?? item.prompt}
                                            class="group border-border bg-muted/30 hover:border-primary/50 focus-visible:outline-ring relative overflow-hidden rounded-lg border transition outline-none hover:shadow-md focus-visible:outline-2 focus-visible:outline-offset-2"
                                            in:fly|global={{
                                                y: 12,
                                                duration: 300,
                                                delay: i * 50,
                                            }}
                                        >
                                            <!-- svelte-ignore a11y_media_has_caption -->
                                            <video
                                                src={item.url}
                                                muted
                                                loop
                                                playsinline
                                                preload="metadata"
                                                style="aspect-ratio: {item.width} / {item.height}"
                                                onmouseenter={hoverPlay}
                                                onmouseleave={hoverPause}
                                                class="w-full object-cover transition-transform duration-300 group-hover:scale-[1.05]"
                                            ></video>
                                            <span
                                                class="pointer-events-none absolute inset-0 flex items-center justify-center bg-black/10 opacity-100 transition-opacity group-hover:opacity-0"
                                            >
                                                <span
                                                    class="flex size-7 items-center justify-center rounded-full bg-black/45 text-white ring-1 ring-white/20 backdrop-blur-sm"
                                                >
                                                    <Icon
                                                        icon="fa6-solid:play"
                                                        class="size-2.5 translate-x-px"
                                                    />
                                                </span>
                                            </span>
                                        </button>
                                    {/each}
                                {/if}
                            </div>
                        </ScrollArea>
                    </div>
                </div>
            {/if}
        </DialogContent>
    </DialogPositioner>
</Dialog>
