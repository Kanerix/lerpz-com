<script lang="ts">
import Icon from "@iconify/svelte";
import {
    Badge,
    Button,
    Card,
    CardContent,
    CardDescription,
    CardHeader,
    CardTitle,
    ScrollArea,
    Skeleton,
} from "@lerpz/ui";
import {
    createInfiniteQuery,
    type InfiniteData,
    useQueryClient,
} from "@tanstack/svelte-query";
import { browser } from "$app/environment";
import {
    analyzeImage,
    analyzeUploadedImage,
    listImages,
} from "$lib/api/images/images.js";
import type {
    ImageAnalysisResponse,
    ImageItem,
    ImageListResponse,
} from "$lib/api/models";
import { msalStore } from "$lib/auth/msal.svelte.js";
import { showError } from "$lib/components/error-dialog/index.js";
import { ErrorState } from "$lib/components/error-state/index.js";
import { queryKeys } from "$lib/query/keys.js";
import { dropZoneVariants, thumbnailVariants } from "./analysis-variants.js";

const PAGE_SIZE = 24;
// Uploads are inlined as base64 in the request body, so keep them reasonable.
const MAX_UPLOAD_BYTES = 20 * 1024 * 1024;

type Mode = "gallery" | "upload";

// The picker is fed by the same list endpoint as the gallery, so images can be
// analysed straight after they're generated.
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
            {
                limit: PAGE_SIZE,
                ...(pageParam ? { cursor: pageParam } : {}),
            },
            { signal },
        );
        if (res.status !== 200) {
            throw new Error("Failed to load images");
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

let mode = $state<Mode>("gallery");

let selectedId = $state<string | null>(null);
const selected = $derived(
    images.find((image) => image.id === selectedId) ?? null,
);

// Bring-your-own-image state. The data URL doubles as the preview `src` and the
// request payload (the API strips the `data:` prefix server-side).
let uploadDataUrl = $state<string | null>(null);
let uploadName = $state<string | null>(null);
let isDragging = $state(false);

let isAnalyzing = $state(false);
let result = $state<ImageAnalysisResponse | null>(null);
let analysisRunId = 0;

$effect(() => {
    void accountKey;
    analysisRunId += 1;
    isAnalyzing = false;
    selectedId = null;
    result = null;
});

// Fall back to any title/tags already persisted on the image so a previously
// analysed image shows its metadata before it's re-run. Uploads have no stored
// metadata, so they only ever show a freshly computed `result`.
const analysis = $derived<ImageAnalysisResponse | null>(
    result ??
        (mode === "gallery" &&
        selected &&
        (selected.title || selected.tags.length > 0)
            ? { title: selected.title ?? "", tags: selected.tags }
            : null),
);

const previewUrl = $derived(
    mode === "upload" ? uploadDataUrl : (selected?.url ?? null),
);
const previewAlt = $derived(
    mode === "upload"
        ? (uploadName ?? "Uploaded image")
        : (selected?.title ?? selected?.prompt ?? "Selected image"),
);
const hasImage = $derived(
    mode === "upload" ? uploadDataUrl !== null : selected !== null,
);

function setMode(next: Mode) {
    if (mode === next) return;
    mode = next;
    result = null;
}

function selectImage(image: ImageItem) {
    if (image.id === selectedId) return;
    selectedId = image.id;
    result = null;
}

function reportError(message: string) {
    showError(new Error(message));
}

function readAsDataUrl(file: File): Promise<string> {
    return new Promise((resolve, reject) => {
        const reader = new FileReader();
        reader.onload = () => resolve(reader.result as string);
        reader.onerror = () =>
            reject(reader.error ?? new Error("Failed to read file"));
        reader.readAsDataURL(file);
    });
}

async function acceptFile(file: File | undefined | null) {
    if (!file) return;
    if (!file.type.startsWith("image/")) {
        reportError("Please choose an image file.");
        return;
    }
    if (file.size > MAX_UPLOAD_BYTES) {
        reportError("That image is too large (max 20 MB).");
        return;
    }
    try {
        uploadDataUrl = await readAsDataUrl(file);
        uploadName = file.name;
        result = null;
    } catch (err) {
        showError(err);
    }
}

function onFileInput(event: Event) {
    const input = event.currentTarget as HTMLInputElement;
    void acceptFile(input.files?.[0]);
    // Allow re-selecting the same file to fire `change` again.
    input.value = "";
}

function onDrop(event: DragEvent) {
    event.preventDefault();
    isDragging = false;
    void acceptFile(event.dataTransfer?.files?.[0]);
}

function clearUpload() {
    uploadDataUrl = null;
    uploadName = null;
    result = null;
}

type ImageListCache =
    ImageListResponse | InfiniteData<ImageListResponse, string | null>;

function applyCachedAnalysis(
    account: string,
    id: string,
    title: string,
    tags: string[],
) {
    queryClient.setQueriesData<ImageListCache>(
        { queryKey: queryKeys.images.all(account) },
        (data) => {
            if (!data) return data;
            const updateItems = (items: ImageItem[]) =>
                items.map((item) =>
                    item.id === id ? { ...item, title, tags } : item,
                );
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

async function analyze() {
    const submissionAccount = accountKey;
    if (!enabled || !submissionAccount || isAnalyzing || !hasImage) return;

    const runId = ++analysisRunId;
    isAnalyzing = true;
    try {
        if (mode === "upload") {
            const image = uploadDataUrl;
            if (!image) return;
            const res = await analyzeUploadedImage({ image });
            if (res.status !== 200) throw res.data;
            if (
                runId !== analysisRunId ||
                submissionAccount !== accountKey ||
                mode !== "upload" ||
                uploadDataUrl !== image
            )
                return;
            result = res.data;
            return;
        }

        const target = selected;
        if (!target) return;
        const res = await analyzeImage(target.id);
        if (res.status !== 200) throw res.data;

        await queryClient.cancelQueries({
            queryKey: queryKeys.images.all(submissionAccount),
        });
        applyCachedAnalysis(
            submissionAccount,
            target.id,
            res.data.title,
            res.data.tags,
        );
        if (
            runId !== analysisRunId ||
            submissionAccount !== accountKey ||
            mode !== "gallery" ||
            selectedId !== target.id
        )
            return;
        result = res.data;
    } catch (err) {
        if (runId !== analysisRunId || submissionAccount !== accountKey) {
            await queryClient.invalidateQueries({
                queryKey: queryKeys.images.all(submissionAccount),
                refetchType: "none",
            });
            return;
        }
        showError(err);
    } finally {
        if (runId === analysisRunId) isAnalyzing = false;
    }
}

// Skeleton placeholders for the picker while the first page loads.
const skeletonCount = 9;
</script>

<ScrollArea class="h-full" orientation="vertical">
    <div class="mx-auto flex w-full max-w-6xl flex-col gap-8 px-4 py-8">
        <header class="flex flex-col gap-3">
            <div class="flex flex-col gap-1">
                <h1 class="text-2xl font-semibold tracking-tight">
                    Image analysis
                </h1>
                <p class="text-sm text-muted-foreground">
                    Detect a title and tags with a vision model, from your
                    generated images or one you bring yourself.
                </p>
            </div>

            <div
                class="inline-flex w-fit max-w-full flex-wrap rounded-lg border border-border bg-muted/30 p-1"
            >
                <Button
                    variant={mode === "gallery" ? "default" : "ghost"}
                    size="sm"
                    onclick={() => setMode("gallery")}
                >
                    <Icon icon="fa6-solid:images" class="size-3.5" />
                    Your images
                </Button>
                <Button
                    variant={mode === "upload" ? "default" : "ghost"}
                    size="sm"
                    onclick={() => setMode("upload")}
                >
                    <Icon
                        icon="fa6-solid:arrow-up-from-bracket"
                        class="size-3.5"
                    />
                    Bring your own
                </Button>
            </div>
        </header>

        <div class="grid gap-6 lg:grid-cols-2">
            <!-- Source -->
            <Card class="flex flex-col">
                <CardHeader>
                    <CardTitle>
                        {mode === "upload"
                            ? "Upload an image"
                            : "Select an image"}
                    </CardTitle>
                    <CardDescription>
                        {mode === "upload"
                            ? "Drop in any image from your device to analyse it."
                            : "Choose one of your generated images to analyse."}
                    </CardDescription>
                </CardHeader>
                <CardContent class="flex flex-1 flex-col gap-4">
                    {#if mode === "upload"}
                        <!-- svelte-ignore a11y_no_static_element_interactions -->
                        <label
                            for="byo-image-input"
                            ondragover={(e) => {
                                e.preventDefault();
                                isDragging = true;
                            }}
                            ondragleave={() => (isDragging = false)}
                            ondrop={onDrop}
                            class={`${dropZoneVariants({ dragging: isDragging })} relative focus-within:outline-2 focus-within:outline-ring`}
                        >
                            <Icon
                                icon="fa6-solid:cloud-arrow-up"
                                class="size-8 text-muted-foreground/60"
                            />
                            <div class="flex flex-col gap-1">
                                <p class="text-base font-medium">
                                    {uploadName ?? "Drop an image here"}
                                </p>
                                <p class="text-sm text-muted-foreground">
                                    {uploadName
                                        ? "Click to choose a different image."
                                        : "or click to browse. PNG or JPEG, up to 20 MB."}
                                </p>
                            </div>
                            <input
                                id="byo-image-input"
                                type="file"
                                accept="image/*"
                                class="sr-only"
                                onchange={onFileInput}
                            >
                        </label>

                        {#if uploadDataUrl}
                            <div class="flex justify-center">
                                <Button
                                    variant="outline"
                                    size="sm"
                                    onclick={clearUpload}
                                >
                                    <Icon
                                        icon="fa6-solid:xmark"
                                        class="size-3.5"
                                    />
                                    Remove image
                                </Button>
                            </div>
                        {/if}
                    {:else if query.isLoading}
                        <div class="grid grid-cols-3 gap-2">
                            {#each Array(skeletonCount) as _, i (i)}
                                <Skeleton
                                    class="aspect-square w-full rounded-lg"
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
                            class="flex flex-1 flex-col items-center justify-center gap-3 rounded-xl border border-dashed border-border px-4 py-16 text-center"
                        >
                            <Icon
                                icon="fa6-solid:images"
                                class="size-8 text-muted-foreground/60"
                            />
                            <div class="flex flex-col gap-1">
                                <p class="text-base font-medium">
                                    No images yet
                                </p>
                                <p class="text-sm text-muted-foreground">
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
                        <div
                            class="grid max-h-112 grid-cols-2 sm:grid-cols-3 gap-2 overflow-y-auto p-1"
                        >
                            {#each images as image (image.id)}
                                {@const isSelected = image.id === selectedId}
                                <button
                                    type="button"
                                    onclick={() => selectImage(image)}
                                    aria-pressed={isSelected}
                                    title={image.title ?? image.prompt}
                                    class={thumbnailVariants({
                                        selected: isSelected,
                                    })}
                                >
                                    <img
                                        src={image.url}
                                        alt={image.title ?? image.prompt}
                                        loading="lazy"
                                        class="size-full object-cover"
                                    >
                                    {#if isSelected}
                                        <span
                                            class="absolute right-1.5 top-1.5 flex size-5 items-center justify-center rounded-full bg-primary text-primary-foreground"
                                        >
                                            <Icon
                                                icon="fa6-solid:check"
                                                class="size-2.5"
                                            />
                                        </span>
                                    {/if}
                                </button>
                            {/each}
                        </div>

                        {#if query.hasNextPage}
                            <div class="flex justify-center">
                                <Button
                                    variant="outline"
                                    size="sm"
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
                </CardContent>
            </Card>

            <!-- Analysis -->
            <Card class="flex flex-col">
                <CardHeader>
                    <CardTitle>Analysis</CardTitle>
                    <CardDescription>
                        The generated title and tags for the selected image.
                    </CardDescription>
                </CardHeader>
                <CardContent class="flex flex-1 flex-col gap-6">
                    {#if !hasImage}
                        <div
                            class="flex flex-1 flex-col items-center justify-center gap-3 text-center text-muted-foreground"
                        >
                            <Icon
                                icon="fa6-solid:magnifying-glass-chart"
                                class="size-8 text-muted-foreground/60"
                            />
                            <div class="flex flex-col gap-1">
                                <p class="text-base font-medium">
                                    {mode === "upload"
                                        ? "No image uploaded"
                                        : "No image selected"}
                                </p>
                                <p class="text-sm">
                                    {mode === "upload"
                                        ? "Upload an image on the left, then run the analysis."
                                        : "Pick an image on the left, then run the analysis."}
                                </p>
                            </div>
                        </div>
                    {:else}
                        <div
                            class="overflow-hidden rounded-xl border border-border bg-muted/30"
                        >
                            <img
                                src={previewUrl}
                                alt={previewAlt}
                                class="max-h-72 w-full object-contain"
                            >
                        </div>

                        {#if isAnalyzing}
                            <div class="flex flex-col gap-3">
                                <Skeleton class="h-5 w-2/3 rounded" />
                                <div class="flex flex-wrap gap-2">
                                    {#each Array(5) as _, i (i)}
                                        <Skeleton
                                            class="h-6 w-16 rounded-full"
                                        />
                                    {/each}
                                </div>
                            </div>
                        {:else if analysis}
                            <div class="flex flex-col gap-2">
                                <h3
                                    class="text-sm font-medium text-muted-foreground"
                                >
                                    Title
                                </h3>
                                <p class="text-base font-medium">
                                    {analysis.title || "Untitled"}
                                </p>
                            </div>
                            <div class="flex flex-col gap-2">
                                <h3
                                    class="text-sm font-medium text-muted-foreground"
                                >
                                    Tags
                                </h3>
                                {#if analysis.tags.length > 0}
                                    <div class="flex flex-wrap gap-2">
                                        {#each analysis.tags as tag (tag)}
                                            <Badge variant="outline"
                                                >{tag}</Badge
                                            >
                                        {/each}
                                    </div>
                                {:else}
                                    <p class="text-sm text-muted-foreground">
                                        No tags returned.
                                    </p>
                                {/if}
                            </div>
                        {:else}
                            <p class="text-sm text-muted-foreground">
                                This image hasn't been analysed yet.
                            </p>
                        {/if}

                        <div class="mt-auto">
                            <Button
                                onclick={analyze}
                                disabled={isAnalyzing}
                                class="w-full"
                            >
                                {#if isAnalyzing}
                                    <Icon
                                        icon="fa6-solid:spinner"
                                        class="size-4 animate-spin"
                                    />
                                    Analyzing…
                                {:else}
                                    <Icon
                                        icon="fa6-solid:wand-magic-sparkles"
                                        class="size-4"
                                    />
                                    {analysis ? "Re-analyze" : "Analyze"}
                                {/if}
                            </Button>
                        </div>
                    {/if}
                </CardContent>
            </Card>
        </div>
    </div>
</ScrollArea>
