<script lang="ts">
import Icon from "@iconify/svelte";
import {
    Badge,
    Button,
    Popover,
    PopoverContent,
    PopoverPositioner,
    PopoverTrigger,
    Separator,
} from "@lerpz/ui";
import { cn } from "@lerpz/ui/lib/utils";
import { tick } from "svelte";
import { modelFavoritesStore } from "$lib/ai/model-favorites.svelte.js";
import {
    groupModelsByProvider,
    modelProviderIcon,
} from "$lib/ai/model-provider.js";
import type { Model } from "$lib/ai/models.svelte.js";
import { DEFAULT_REASONING_LEVEL, REASONING_LEVELS } from "./reasoning.js";

let {
    models = [],
    isModelsLoading = false,
    disabled = false,
    value = null,
    onSelect,
    getReasoningLevel,
    onReasoningChange,
    getAnchorRect,
    class: className,
    triggerLabel,
    placement = "top",
}: {
    models?: Model[];
    isModelsLoading?: boolean;
    disabled?: boolean;
    value?: string | null;
    onSelect: (value: string | null) => void;
    getReasoningLevel?: (model: Model) => string | null;
    onReasoningChange?: (model: Model, level: string) => void;
    getAnchorRect?: () => DOMRect | null;
    class?: string;
    triggerLabel?: string;
    placement?: "top" | "right-start";
} = $props();

const providers = $derived(groupModelsByProvider(models));
const catalogue = $derived(providers.flatMap((provider) => provider.models));

let open = $state(false);
let view = $state<"providers" | "models" | "detail">("providers");
let providerValue = $state<string | null>(null);
let detailValue = $state<string | null>(null);
let listRef = $state<HTMLUListElement | null>(null);
let detailBackButton = $state<HTMLButtonElement | null>(null);

const selectedModel = $derived<Model | null>(
    catalogue.find((m) => m.value === value) ?? null,
);

const activeProvider = $derived(
    providers.find((provider) => provider.value === providerValue) ?? null,
);

const favoriteModels = $derived<Model[]>(
    activeProvider?.models.filter((m) =>
        modelFavoritesStore.isFavorite(m.value),
    ) ?? [],
);

const nonFavoriteModels = $derived<Model[]>(
    activeProvider?.models.filter(
        (m) => !modelFavoritesStore.isFavorite(m.value),
    ) ?? [],
);

const detailModel = $derived<Model | null>(
    activeProvider?.models.find((m) => m.value === detailValue) ?? null,
);

const positioning = $derived({
    placement,
    gutter: 8,
    ...(getAnchorRect ? { getAnchorRect } : {}),
});

function handleOpenChange(details: { open: boolean }) {
    open = details.open;
    if (details.open) {
        view = "providers";
        providerValue = null;
        detailValue = null;
    }
}

async function focusListItem(itemValue: string | null) {
    await tick();
    const items = Array.from(
        listRef?.querySelectorAll<HTMLButtonElement>("[data-picker-item]") ??
            [],
    );
    const item = items.find((item) => item.dataset.pickerItem === itemValue);
    (item ?? items[0])?.focus();
}

async function openProvider(provider: string) {
    providerValue = provider;
    view = "models";
    await focusListItem(value);
}

async function backToProviders() {
    view = "providers";
    await focusListItem(providerValue);
}

async function openDetail(modelValue: string | null) {
    if (!modelValue) return;
    detailValue = modelValue;
    view = "detail";
    await tick();
    detailBackButton?.focus();
}

async function backToList() {
    view = "models";
    await focusListItem(detailValue ?? value);
}

function selectModel(modelValue: string | null) {
    onSelect(modelValue);
    open = false;
}

const reasoningLevel = $derived<string | null>(
    detailModel?.reasoning && getReasoningLevel
        ? (getReasoningLevel(detailModel) ?? DEFAULT_REASONING_LEVEL)
        : null,
);

function setReasoningLevel(level: string) {
    if (!detailModel?.reasoning) return;
    onReasoningChange?.(detailModel, level);
}

function handleListKeydown(e: KeyboardEvent) {
    if (e.key === "ArrowLeft" && view === "models") {
        e.preventDefault();
        void backToProviders();
        return;
    }

    const items = Array.from(
        listRef?.querySelectorAll<HTMLButtonElement>("[data-picker-item]") ??
            [],
    );
    if (items.length === 0) return;
    const currentIndex = items.indexOf(e.currentTarget as HTMLButtonElement);
    let nextIndex: number;

    switch (e.key) {
        case "ArrowDown":
            nextIndex = (currentIndex + 1) % items.length;
            break;
        case "ArrowUp":
            nextIndex = (currentIndex - 1 + items.length) % items.length;
            break;
        case "Home":
            nextIndex = 0;
            break;
        case "End":
            nextIndex = items.length - 1;
            break;
        default:
            return;
    }

    e.preventDefault();
    items[nextIndex]?.focus();
}
</script>

{#snippet modelRow(model: Model)}
    {@const isSelected = model.value === value}
    {@const isFavorite = modelFavoritesStore.isFavorite(model.value)}
    <li>
        <div
            class={cn(
                "flex w-full items-center gap-1 rounded-md pr-1 transition-colors",
                "hover:bg-muted has-[:focus-visible]:bg-muted",
                isSelected && "bg-muted",
            )}
        >
            <button
                type="button"
                class="flex min-w-0 grow cursor-pointer items-center gap-2 rounded-md py-2 pl-2.5 text-left text-sm"
                data-picker-item={model.value ?? ""}
                aria-current={isSelected ? "true" : undefined}
                onkeydown={handleListKeydown}
                onclick={() => openDetail(model.value)}
            >
                <Icon
                    icon={modelProviderIcon(model.provider)}
                    class="size-4 shrink-0"
                />
                <span class="min-w-0 grow truncate">{model.label}</span>
                {#if isSelected}
                    <Icon
                        icon="fa6-solid:check"
                        class="size-4 shrink-0 text-primary"
                    />
                {/if}
                <Icon
                    icon="fa6-solid:angle-right"
                    class="size-3.5 shrink-0 opacity-40"
                />
            </button>
            <button
                type="button"
                class={cn(
                    "flex size-7 shrink-0 cursor-pointer items-center justify-center rounded-md transition-colors",
                    "text-muted-foreground hover:bg-background/80 hover:text-foreground",
                    isFavorite && "text-chart-1 hover:text-chart-1",
                )}
                aria-pressed={isFavorite}
                aria-label={isFavorite
                    ? "Remove from favorites"
                    : "Add to favorites"}
                onclick={() => modelFavoritesStore.toggle(model.value)}
            >
                <Icon
                    icon={isFavorite ? "fa6-solid:star" : "fa6-regular:star"}
                    class="size-3.5"
                />
            </button>
        </div>
    </li>
{/snippet}

<Popover
    {open}
    onOpenChange={handleOpenChange}
    {positioning}
    initialFocusEl={() =>
        listRef?.querySelector<HTMLButtonElement>("[data-picker-item]") ?? null}
>
    <PopoverTrigger
        {disabled}
        class={cn(
            "inline-flex min-h-9 min-w-0 max-w-full items-center gap-1.5 rounded-4xl px-3 text-sm",
            "border border-transparent bg-transparent transition-colors",
            "hover:bg-sidebar-accent hover:text-sidebar-accent-foreground",
            "data-[state=open]:bg-sidebar-accent data-[state=open]:text-sidebar-accent-foreground",
            className,
        )}
        aria-label={selectedModel
            ? `Select model: ${selectedModel.label}`
            : "Select model"}
    >
        {#if isModelsLoading}
            <Icon icon="fa6-solid:spinner" class="animate-spin" />
        {:else if selectedModel}
            <Icon
                icon={modelProviderIcon(selectedModel.provider)}
                class="size-4 shrink-0"
            />
        {:else}
            <Icon icon="fa6-solid:robot" />
        {/if}
        <span class="max-w-40 truncate">
            {triggerLabel ?? selectedModel?.label ?? "Select model"}
        </span>
        <Icon icon="fa6-solid:angle-up" class="size-4 opacity-60" />
    </PopoverTrigger>

    <PopoverPositioner>
        <PopoverContent
            class="model-picker flex max-h-(--available-height) w-[min(20rem,calc(100vw-2rem))] min-w-0 flex-col overflow-hidden rounded-xl p-0 text-left"
        >
            {#if view === "providers"}
                <div
                    class="shrink-0 px-3 pt-3 pb-1.5 text-xs font-medium text-muted-foreground"
                >
                    Providers
                </div>
                <div class="min-h-0 overflow-y-auto">
                    <ul
                        bind:this={listRef}
                        class="flex flex-col gap-0.5 p-1.5"
                        aria-label="Available providers"
                    >
                        {#if isModelsLoading}
                            <li class="px-3 py-2 text-sm text-muted-foreground">
                                <Icon
                                    icon="fa6-solid:spinner"
                                    class="mr-1.5 inline animate-spin"
                                />
                                Loading models…
                            </li>
                        {:else if providers.length === 0}
                            <li class="px-3 py-2 text-sm text-muted-foreground">
                                No models available
                            </li>
                        {:else}
                            {#each providers as provider (provider.value)}
                                {@const hasSelectedModel = provider.models.some(
                                    (model) => model.value === value,
                                )}
                                <li>
                                    <button
                                        type="button"
                                        class="flex w-full cursor-pointer items-center gap-2 rounded-md px-2.5 py-2 text-left text-sm transition-colors hover:bg-muted focus-visible:bg-muted"
                                        data-picker-item={provider.value}
                                        onkeydown={handleListKeydown}
                                        onclick={() =>
                                            openProvider(provider.value)}
                                    >
                                        <Icon
                                            icon={provider.icon}
                                            class="size-4 shrink-0"
                                        />
                                        <span class="min-w-0 grow truncate"
                                            >{provider.label}</span
                                        >
                                        <span
                                            class="text-xs text-muted-foreground"
                                            >{provider.models.length}</span
                                        >
                                        {#if hasSelectedModel}
                                            <Icon
                                                icon="fa6-solid:check"
                                                class="size-4 shrink-0 text-primary"
                                            />
                                        {/if}
                                        <Icon
                                            icon="fa6-solid:angle-right"
                                            class="size-3.5 shrink-0 opacity-40"
                                        />
                                    </button>
                                </li>
                            {/each}
                        {/if}
                    </ul>
                </div>
            {:else if view === "models"}
                <div class="flex shrink-0 items-center gap-2 border-b p-2">
                    <button
                        type="button"
                        class="flex shrink-0 cursor-pointer items-center gap-1.5 rounded-md px-2 py-1.5 text-sm font-medium text-muted-foreground transition-colors hover:bg-muted hover:text-foreground"
                        onclick={backToProviders}
                    >
                        <Icon icon="fa6-solid:angle-left" class="size-3.5" />
                        Providers
                    </button>
                    {#if activeProvider}
                        <span class="min-w-0 truncate text-sm font-medium"
                            >{activeProvider.label}</span
                        >
                    {/if}
                </div>
                <div class="min-h-0 overflow-y-auto">
                    <ul
                        bind:this={listRef}
                        class="flex flex-col gap-0.5 p-1.5"
                        aria-label={`${activeProvider?.label ?? "Provider"} models`}
                    >
                        {#if isModelsLoading}
                            <li class="px-3 py-2 text-sm text-muted-foreground">
                                <Icon
                                    icon="fa6-solid:spinner"
                                    class="mr-1.5 inline animate-spin"
                                />
                                Loading models…
                            </li>
                        {:else if !activeProvider}
                            <li class="px-3 py-2 text-sm text-muted-foreground">
                                No models available
                            </li>
                        {:else}
                            {#if favoriteModels.length > 0}
                                <li
                                    aria-hidden="true"
                                    class="px-2.5 pt-1 pb-1 text-xs font-medium text-muted-foreground"
                                >
                                    Favorites
                                </li>
                                {#each favoriteModels as model (`fav-${model.value}`)}
                                    {@render modelRow(model)}
                                {/each}
                                <li
                                    aria-hidden="true"
                                    class="px-2.5 pt-2 pb-1 text-xs font-medium text-muted-foreground"
                                >
                                    All models
                                </li>
                            {/if}
                            {#each nonFavoriteModels as model (model.value)}
                                {@render modelRow(model)}
                            {/each}
                        {/if}
                    </ul>
                </div>
            {:else if detailModel}
                {@const isDetailFavorite = modelFavoritesStore.isFavorite(
                    detailModel.value,
                )}
                <!-- Single model page -->
                <div class="flex shrink-0 items-center gap-2 border-b p-2">
                    <button
                        bind:this={detailBackButton}
                        type="button"
                        class="flex cursor-pointer items-center gap-1.5 rounded-md px-2 py-1.5 text-sm font-medium text-muted-foreground transition-colors hover:bg-muted hover:text-foreground"
                        onclick={backToList}
                    >
                        <Icon icon="fa6-solid:angle-left" class="size-3.5" />
                        Models
                    </button>
                    <button
                        type="button"
                        class={cn(
                            "ml-auto flex size-8 shrink-0 cursor-pointer items-center justify-center rounded-md transition-colors",
                            "text-muted-foreground hover:bg-muted hover:text-foreground",
                            isDetailFavorite &&
                                "text-chart-1 hover:text-chart-1",
                        )}
                        aria-pressed={isDetailFavorite}
                        aria-label={isDetailFavorite
                            ? "Remove from favorites"
                            : "Add to favorites"}
                        onclick={() =>
                            modelFavoritesStore.toggle(detailModel.value)}
                    >
                        <Icon
                            icon={isDetailFavorite
                                ? "fa6-solid:star"
                                : "fa6-regular:star"}
                            class="size-4"
                        />
                    </button>
                </div>

                <div class="min-h-0 overflow-y-auto">
                    <div class="flex flex-col gap-4 p-4">
                        <div class="flex items-start gap-3">
                            <Icon
                                icon={modelProviderIcon(detailModel.provider)}
                                class="size-9 shrink-0"
                            />
                            <div class="flex min-w-0 grow flex-col gap-1">
                                <h3
                                    class="text-base leading-tight font-semibold"
                                >
                                    {detailModel.label}
                                </h3>
                                {#if detailModel.provider}
                                    <p class="text-xs text-muted-foreground">
                                        {detailModel.provider}
                                    </p>
                                {/if}
                            </div>
                        </div>

                        {#if detailModel.description}
                            <p
                                class="text-sm leading-relaxed text-muted-foreground"
                            >
                                {detailModel.description}
                            </p>
                        {/if}

                        {#if detailModel.modalities.length > 0 ||
                            detailModel.features.length > 0}
                            <div class="flex flex-col gap-2">
                                <span
                                    class="text-xs font-medium text-muted-foreground"
                                >
                                    Tags
                                </span>
                                <div class="flex flex-wrap gap-1.5">
                                    {#each detailModel.modalities as modality (modality)}
                                        <Badge variant="secondary"
                                            >{modality}</Badge
                                        >
                                    {/each}
                                    {#each detailModel.features as feature (feature)}
                                        <Badge variant="outline"
                                            >{feature}</Badge
                                        >
                                    {/each}
                                </div>
                            </div>
                        {/if}

                        <Separator />

                        <div class="flex flex-col gap-3">
                            <span
                                class="text-xs font-medium text-muted-foreground"
                            >
                                Settings
                            </span>
                            {#if detailModel.reasoning && onReasoningChange}
                                <div class="flex flex-col gap-2">
                                    <div class="flex flex-col">
                                        <span class="text-sm font-medium"
                                            >Reasoning</span
                                        >
                                        <span
                                            class="text-xs text-muted-foreground"
                                        >
                                            Let the model think through problems
                                            step by step.
                                        </span>
                                    </div>
                                    <div
                                        class="inline-flex gap-0.5 rounded-md border p-0.5"
                                        role="group"
                                        aria-label="Reasoning level"
                                    >
                                        {#each REASONING_LEVELS as level (level.value)}
                                            <Button
                                                variant={reasoningLevel ===
                                                level.value
                                                    ? "default"
                                                    : "ghost"}
                                                size="xs"
                                                class="flex-1"
                                                aria-pressed={reasoningLevel ===
                                                    level.value}
                                                onclick={() =>
                                                    setReasoningLevel(
                                                        level.value,
                                                    )}
                                            >
                                                {level.label}
                                            </Button>
                                        {/each}
                                    </div>
                                </div>
                            {:else}
                                <p class="text-xs text-muted-foreground">
                                    This model has no configurable settings.
                                </p>
                            {/if}
                        </div>
                    </div>
                </div>

                <div class="shrink-0 border-t p-3">
                    <Button
                        class="w-full"
                        variant={detailModel.value === value
                            ? "secondary"
                            : "default"}
                        disabled={detailModel.value === value}
                        onclick={() => selectModel(detailModel.value)}
                    >
                        {#if detailModel.value === value}
                            <Icon icon="fa6-solid:check" />
                            Selected
                        {:else}
                            Use this model
                        {/if}
                    </Button>
                </div>
            {:else}
                <div
                    class="flex flex-1 items-center justify-center p-4 text-sm text-muted-foreground"
                >
                    Select a model to see details
                </div>
            {/if}
        </PopoverContent>
    </PopoverPositioner>
</Popover>

<style>
:global(.model-picker button:focus-visible) {
    outline: 2px solid var(--ring);
    outline-offset: -2px;
}

@media (pointer: coarse) {
    :global(.model-picker button) {
        min-width: 44px;
        min-height: 44px;
    }
}
</style>
