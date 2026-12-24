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
import ClapperSettings from "./ClapperSettings.svelte";
import ClapperStatusBar from "./ClapperStatusBar.svelte";
import { clapperStore } from "./clapper.store.svelte.js";
import type { ClapperSubmitArgs } from "./clapper-context.svelte.js";
import { setClapperContext } from "./clapper-context.svelte.js";

let {
    onSubmit,
    onEnhance,
    models = [],
    isModelsLoading = false,
    isGenerating = false,
    docked = false,
    height = $bindable(0),
    error = null,
    class: className = "",
}: {
    onSubmit?: (args: ClapperSubmitArgs) => void | Promise<void>;
    onEnhance?: (prompt: string) => Promise<string>;
    models?: Model[];
    isModelsLoading?: boolean;
    isGenerating?: boolean;
    docked?: boolean;
    height?: number;
    error?: string | null;
    class?: string;
} = $props();

let isSubmitPending = $state(false);
let isEnhancePending = $state(false);

const isPending = $derived(isSubmitPending || isEnhancePending || isGenerating);
const isDocked = $derived(docked || isSubmitPending || isGenerating);

const starterPrompts = [
    {
        label: "Follow a cinematic landscape",
        icon: "fa6-solid:mountain-sun",
        prompt: "A slow aerial tracking shot over misty mountains at sunrise, with warm golden light and clouds drifting between the peaks. Cinematic and photorealistic.",
    },
    {
        label: "Bring a product into focus",
        icon: "fa6-solid:camera",
        prompt: "A smooth camera orbit around a ceramic coffee cup on a wooden table, with steam rising in soft morning window light. Shallow depth of field and a gentle push-in.",
    },
    {
        label: "Animate a playful character",
        icon: "fa6-solid:wand-magic-sparkles",
        prompt: "A small paper fox trots through a colourful handmade forest, pauses to look at a butterfly, then follows it. Stop-motion style with a gentle side-tracking camera.",
    },
];

// Only video-generation models make sense in the clapper.
const availableModels = $derived(filterModelsByModality(models, "video"));
const selectedModel = $derived(
    isModelsLoading
        ? undefined
        : availableModels.find((model) => model.value === clapperStore.model),
);
const canSubmit = $derived(
    !isPending && !!clapperStore.prompt.trim() && !!selectedModel?.value,
);

let textareaEl = $state<HTMLTextAreaElement | null>(null);
let cardEl = $state<HTMLDivElement | null>(null);

// Focus once the input is rendered (it mounts with the composer's intro).
$effect(() => {
    textareaEl?.focus();
});

$effect(() => {
    clapperStore.setClapperAnchor(cardEl);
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
    clapperStore.prompt;
    autosize();
});

$effect(() => {
    if (clapperStore.modelSelectionCleared) return;
    const next = resolveModelSelection(
        availableModels,
        clapperStore.model,
        isModelsLoading,
    );
    if (next !== clapperStore.model) clapperStore.setModel(next);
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

setClapperContext({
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
    const args: ClapperSubmitArgs = {
        prompt: clapperStore.prompt.trim(),
        model: model.value,
        aspectRatio: clapperStore.aspectRatio,
        duration: clapperStore.duration,
    };
    isSubmitPending = true;
    try {
        if (onSubmit) await onSubmit(args);
        clapperStore.setPrompt("");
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

async function selectStarter(prompt: string) {
    clapperStore.setPrompt(prompt);
    await tick();
    textareaEl?.focus();
}

function handleKeydown(e: KeyboardEvent) {
    // Enter submits; Shift+Enter (or Ctrl/Cmd+Enter) inserts a newline.
    if (e.key === "Enter" && !e.shiftKey) {
        e.preventDefault();
        submit();
    }
}

function handleInput(e: Event) {
    clapperStore.setPrompt((e.target as HTMLTextAreaElement).value);
    autosize();
}
</script>

<GenerationComposer
    title="What scene do you have in mind?"
    docked={isDocked}
    showSuggestions={clapperStore.prompt.length === 0}
    bind:cardEl
    bind:height
    class={className}
>
    {#snippet statusBar()}
        <ClapperStatusBar {isGenerating} {error} />
    {/snippet}
    {#snippet suggestions()}
        {#each starterPrompts as starter (starter.label)}
            <Button
                variant="ghost"
                onclick={() => selectStarter(starter.prompt)}
                class="min-h-9 w-full justify-start gap-3 px-2 py-2 text-left text-sm font-normal text-muted-foreground"
            >
                <Icon icon={starter.icon} class="size-3.5" aria-hidden="true" />
                {starter.label}
            </Button>
        {/each}
    {/snippet}
    <label for="video-prompt" class="sr-only">Video prompt</label>
    <PromptInputRow class="items-center gap-2">
        <ClapperSettings {isPending} />
        <textarea
            id="video-prompt"
            bind:this={textareaEl}
            value={clapperStore.prompt}
            oninput={handleInput}
            onkeydown={handleKeydown}
            disabled={isPending}
            placeholder="Describe the video you want to create…"
            rows="1"
            class={cn(
                "min-w-0 flex-1 resize-none rounded-none bg-transparent p-0 text-base",
                "leading-relaxed placeholder:text-muted-foreground focus-visible:outline-hidden",
                "disabled:cursor-wait disabled:opacity-60",
            )}
        ></textarea>
        <div class="ml-auto flex shrink-0 items-center gap-1">
            <PromptEnhanceAction
                prompt={clapperStore.prompt}
                onChange={(prompt) => clapperStore.setPrompt(prompt)}
                enhance={onEnhance ? enhance : undefined}
                {isPending}
                {isEnhancePending}
            />
            <PromptSubmitButton
                loading={isSubmitPending || isGenerating}
                disabled={!canSubmit}
                label="Generate video"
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
