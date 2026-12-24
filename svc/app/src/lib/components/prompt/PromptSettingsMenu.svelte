<script lang="ts">
import Icon from "@iconify/svelte";
import {
    Button,
    Popover,
    PopoverContent,
    PopoverPositioner,
    PopoverTrigger,
    Separator,
} from "@lerpz/ui";
import type { Snippet } from "svelte";
import type { Model } from "$lib/ai/models.svelte.js";
import ModelSelector from "$lib/components/model-selector/ModelSelector.svelte";

let {
    label = "Prompt settings",
    models,
    model,
    isModelsLoading = false,
    disabled = false,
    onModelChange,
    onReset,
    getReasoningLevel,
    onReasoningChange,
    children,
}: {
    label?: string;
    models: Model[];
    model: string | null;
    isModelsLoading?: boolean;
    disabled?: boolean;
    onModelChange: (value: string | null) => void;
    onReset: () => void;
    getReasoningLevel?: (model: Model) => string | null;
    onReasoningChange?: (model: Model, level: string) => void;
    children?: Snippet;
} = $props();

let open = $state(false);
let menuContent = $state<HTMLDivElement | null>(null);
const unavailableItems = [
    {
        label: "Upload Files",
        icon: "fa6-solid:arrow-up-from-bracket",
        submenu: false,
    },
    { label: "Skills", icon: "fa6-solid:flask", submenu: true },
    { label: "Knowledge", icon: "fa6-regular:file-lines", submenu: true },
    { label: "Connectors", icon: "fa6-solid:plug", submenu: true },
];
</script>

<Popover
    side="top"
    align="start"
    {open}
    onOpenChange={(details: { open: boolean }) => (open = details.open)}
    lazyMount
    unmountOnExit
>
    <PopoverTrigger
        {disabled}
        aria-label="Open settings menu"
        title="Open settings menu"
        class="flex size-9 shrink-0 items-center justify-center rounded-lg text-muted-foreground transition-colors hover:bg-muted hover:text-foreground focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ring disabled:cursor-default disabled:opacity-50 pointer-coarse:size-11"
    >
        <Icon icon="fa6-solid:plus" class="size-4" aria-hidden="true" />
    </PopoverTrigger>
    <PopoverPositioner>
        <PopoverContent
            aria-label={label}
            class="pointer-events-auto max-h-[calc(100svh-8rem)] w-72 max-w-[calc(100vw-2rem)] overflow-y-auto rounded-2xl p-2"
        >
            <div bind:this={menuContent}>
                <ModelSelector
                    placement="right-start"
                    getAnchorRect={() =>
                        menuContent?.parentElement?.getBoundingClientRect() ??
                        null}
                    triggerLabel="Model selection"
                    class="min-h-10 w-full gap-3 rounded-lg px-3 text-sm [&>span]:max-w-none [&>span]:flex-1 [&>span]:text-left [&>svg:last-child]:rotate-90 pointer-coarse:min-h-11"
                    {disabled}
                    {models}
                    {isModelsLoading}
                    value={model}
                    onSelect={(value) => {
                        onModelChange(value);
                        open = false;
                    }}
                    {getReasoningLevel}
                    {onReasoningChange}
                />
                {#if children}
                    <Separator class="my-2" />
                    {@render children()}
                    <Separator class="my-2" />
                {/if}
                {#each unavailableItems as item (item.label)}
                    <Button
                        variant="ghost"
                        disabled
                        title="Not available yet"
                        class="min-h-10 w-full justify-start gap-3 rounded-lg px-3 py-2 text-left text-sm pointer-coarse:min-h-11"
                    >
                        <Icon
                            icon={item.icon}
                            class="size-4"
                            aria-hidden="true"
                        />
                        <span>{item.label}</span>
                        {#if item.submenu}
                            <Icon
                                icon="fa6-solid:angle-right"
                                class="ml-auto size-3"
                                aria-hidden="true"
                            />
                        {/if}
                    </Button>
                {/each}
                <Separator class="my-2" />
                <Button
                    variant="ghost"
                    {disabled}
                    onclick={() => {
                        onReset();
                        open = false;
                    }}
                    class="min-h-10 w-full justify-start gap-3 rounded-lg px-3 py-2 text-left text-sm pointer-coarse:min-h-11"
                >
                    <Icon
                        icon="fa6-solid:arrow-rotate-left"
                        class="size-4"
                        aria-hidden="true"
                    />
                    Reset input
                </Button>
            </div>
        </PopoverContent>
    </PopoverPositioner>
</Popover>
