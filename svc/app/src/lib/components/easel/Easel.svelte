<script lang="ts">
import Icon from "@iconify/svelte";
import { Button, PromptInputRow } from "@lerpz/ui";
import { cn } from "@lerpz/ui/lib/utils";
import { tick } from "svelte";
import { resolveModelSelection } from "$lib/ai/model-provider.js";
import { filterModelsByModality, type Model } from "$lib/ai/models.svelte.js";
import GenerationComposer from "$lib/components/prompt/GenerationComposer.svelte";
import { PromptSubmitButton } from "$lib/components/prompt/index.js";
import PromptEnhanceAction from "$lib/components/prompt/PromptEnhanceAction.svelte";
import EaselSettings from "./EaselSettings.svelte";
import EaselStatusBar from "./EaselStatusBar.svelte";
import { easelStore } from "./easel.store.svelte.js";
import type { EaselSubmitArgs } from "./easel-context.svelte.js";
import { setEaselContext } from "./easel-context.svelte.js";

let {
    onSubmit,
    onEnhance,
    models = [],
    isModelsLoading = false,
    isGenerating = false,
    error = null,
    docked = false,
    height = $bindable(0),
    class: className = "",
}: {
    onSubmit?: (args: EaselSubmitArgs) => void | Promise<void>;
    onEnhance?: (prompt: string) => Promise<string>;
    models?: Model[];
    isModelsLoading?: boolean;
    isGenerating?: boolean;
    error?: string | null;
    docked?: boolean;
    height?: number;
    class?: string;
} = $props();

let isSubmitPending = $state(false);
let isEnhancePending = $state(false);

const isPending = $derived(isSubmitPending || isEnhancePending || isGenerating);
const isDocked = $derived(docked || isSubmitPending || isGenerating);

const starterPrompts = [
    {
        label: "Photograph a product",
        icon: "fa6-solid:camera",
        prompt: "A studio photograph of a ceramic coffee cup on a warm neutral background, soft side lighting, crisp detail, minimal composition.",
    },
    {
        label: "Illustrate a storybook scene",
        icon: "fa6-solid:paintbrush",
        prompt: "A watercolour storybook illustration of a fox exploring a woodland village, cosy cottages, autumn leaves and warm evening light.",
    },
    {
        label: "Create a cinematic landscape",
        icon: "fa6-solid:mountain-sun",
        prompt: "A cinematic landscape of a mountain lake at sunrise, mist over still water, dramatic peaks reflected in the lake, wide composition.",
    },
];

// Only image-generation models make sense in the easel.
const availableModels = $derived(filterModelsByModality(models, "image"));
const selectedModel = $derived(
    isModelsLoading
        ? undefined
        : availableModels.find((model) => model.value === easelStore.model),
);
const canSubmit = $derived(
    !isPending && !!easelStore.prompt.trim() && !!selectedModel?.value,
);

let textareaEl = $state<HTMLTextAreaElement | null>(null);
let cardEl = $state<HTMLDivElement | null>(null);

// Focus once the input is rendered (it mounts with the composer's intro).
$effect(() => {
    textareaEl?.focus();
});

$effect(() => {
    easelStore.setEaselAnchor(cardEl);
});

// Grow the textarea with its content, up to a sensible ceiling.
function autosize() {
    const el = textareaEl;
    if (!el) return;
    el.style.height = "auto";
    el.style.height = `${Math.min(el.scrollHeight, 240)}px`;
}

$effect(() => {
    // Re-run autosize when the prompt is changed programmatically (e.g. enhance).
    easelStore.prompt;
    autosize();
});

$effect(() => {
    if (easelStore.modelSelectionCleared) return;
    const next = resolveModelSelection(
        availableModels,
        easelStore.model,
        isModelsLoading,
    );
    if (next !== easelStore.model) easelStore.setModel(next);
});

$effect(() => {
    if (!isPending) return;
    const handler = (e: BeforeUnloadEvent) => {
        e.preventDefault();
        return "";
    };
    window.addEventListener("beforeunload", handler);
    return () => window.removeEventListener("beforeunload", handler);
});

setEaselContext({
    get models() {
        return availableModels;
    },
    get isModelsLoading() {
        return isModelsLoading;
    },
    submit,
    get isSubmitPending() {
        return isSubmitPending;
    },
    enhance,
    get isEnhancePending() {
        return isEnhancePending;
    },
    get isPending() {
        return isPending;
    },
});

async function submit() {
    const model = selectedModel;
    if (!canSubmit || !model?.value) return;
    const args: EaselSubmitArgs = {
        prompt: easelStore.prompt.trim(),
        model: model.value,
        aspectRatio: easelStore.aspectRatio,
        count: easelStore.count,
    };
    isSubmitPending = true;
    try {
        if (onSubmit) await onSubmit(args);
        easelStore.setPrompt("");
    } finally {
        isSubmitPending = false;
    }
}

async function enhance(prompt: string): Promise<string> {
    if (!onEnhance) return prompt;
    isEnhancePending = true;
    try {
        return await onEnhance(prompt);
    } finally {
        isEnhancePending = false;
    }
}

function handleKeydown(e: KeyboardEvent) {
    // Enter submits; Shift+Enter (or Ctrl/Cmd+Enter) inserts a newline.
    if (e.key === "Enter" && !e.shiftKey) {
        e.preventDefault();
        submit();
    }
}

async function selectStarter(prompt: string) {
    easelStore.setPrompt(prompt);
    await tick();
    textareaEl?.focus();
}

function handleInput(e: Event) {
    easelStore.setPrompt((e.target as HTMLTextAreaElement).value);
    autosize();
}
</script>

<GenerationComposer
    title="What would you like to create?"
    docked={isDocked}
    showSuggestions={easelStore.prompt.length === 0}
    bind:cardEl
    bind:height
    class={className}
>
    {#snippet statusBar()}
        <EaselStatusBar {isGenerating} {error} />
    {/snippet}
    {#snippet suggestions()}
        {#each starterPrompts as starter (starter.label)}
            <Button
                variant="ghost"
                disabled={isPending}
                onclick={() => selectStarter(starter.prompt)}
                class="text-muted-foreground min-h-9 w-full justify-start gap-3 px-2 py-2 text-left text-sm font-normal"
            >
                <Icon icon={starter.icon} class="size-3.5" aria-hidden="true" />
                {starter.label}
            </Button>
        {/each}
    {/snippet}
    <label for="image-prompt" class="sr-only">Image prompt</label>
    <PromptInputRow class="items-center gap-2">
        <EaselSettings {isPending} />
        <textarea
            id="image-prompt"
            bind:this={textareaEl}
            value={easelStore.prompt}
            oninput={handleInput}
            onkeydown={handleKeydown}
            disabled={isPending}
            placeholder="Describe the image you want to create…"
            rows="1"
            class={cn(
                "min-w-0 flex-1 resize-none rounded-none bg-transparent p-0 text-base",
                "placeholder:text-muted-foreground leading-relaxed focus-visible:outline-hidden",
                "disabled:cursor-wait disabled:opacity-60",
            )}
        ></textarea>
        <div class="ml-auto flex shrink-0 items-center gap-1">
            <PromptEnhanceAction
                prompt={easelStore.prompt}
                onChange={(prompt) => easelStore.setPrompt(prompt)}
                enhance={onEnhance ? enhance : undefined}
                {isPending}
                {isEnhancePending}
            />
            <PromptSubmitButton
                loading={isSubmitPending || isGenerating}
                disabled={!canSubmit}
                label="Generate image"
                onclick={submit}
                class="size-9 rounded-xl shadow-none pointer-coarse:size-11"
            />
        </div>
    </PromptInputRow>
</GenerationComposer>

<style>
textarea {
    max-height: 240px;
    overflow-y: auto;
}
</style>
