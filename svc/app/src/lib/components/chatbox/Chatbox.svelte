<script lang="ts">
import Icon from "@iconify/svelte";
import { Button, PromptComposer, PromptInputRow } from "@lerpz/ui";
import { cubicOut } from "svelte/easing";
import { resolveModelSelection } from "$lib/ai/model-provider.js";
import { filterModelsByModality, type Model } from "$lib/ai/models.svelte.js";
import { chatboxStore } from "$lib/components/chatbox/chatbox.store.svelte.js";
import { ErrorDialog } from "$lib/components/error-dialog/index.js";
import { REASONING_KEY } from "$lib/components/model-selector/reasoning.js";
import { PromptSubmitButton } from "$lib/components/prompt/index.js";
import { fly } from "$lib/utils/transitions.js";
import ChatboxSettings from "./ChatboxSettings.svelte";
import ChatStatusBar from "./ChatStatusBar.svelte";
import type { ChatboxSubmitArgs } from "./chatbox-context.svelte.js";
import { setChatboxContext } from "./chatbox-context.svelte.js";
import MarkdownEditor from "./MarkdownEditor.svelte";

const placeholder = "What would you like to explore?";

let {
    onSubmit,
    onStop,
    onEnhance,
    models = [],
    isModelsLoading = false,
    isStreaming = false,
    isThinking = false,
    isSaved = false,
    error = null,
    errorValue = null,
    loadModels = async () => {},
}: {
    onSubmit?: (args: ChatboxSubmitArgs) => void | Promise<void>;
    onStop?: () => void;
    onEnhance?: (prompt: string) => Promise<string>;
    models?: Model[];
    isModelsLoading?: boolean;
    isStreaming?: boolean;
    isThinking?: boolean;
    isSaved?: boolean;
    error?: string | null;
    errorValue?: unknown;
    loadModels?: (mode?: string) => Promise<void>;
} = $props();

let showSettings = $state(true);
let isSubmitPending = $state(false);
let isEnhancePending = $state(false);

let errorDialogOpen = $state(false);
let lastShownError: unknown = null;

$effect(() => {
    const current = errorValue;
    if (current == null) {
        lastShownError = null;
        return;
    }
    if (current !== lastShownError) {
        lastShownError = current;
        errorDialogOpen = true;
    }
});

const isPending = $derived(isSubmitPending || isEnhancePending || isStreaming);

// Only text-generation models make sense in the chat surface.
const availableModels = $derived(filterModelsByModality(models, "text"));
const selectedModel = $derived(
    isModelsLoading
        ? undefined
        : availableModels.find((model) => model.value === chatboxStore.model),
);
const canSubmit = $derived(
    !isPending && !!chatboxStore.prompt.trim() && !!selectedModel?.value,
);

let cardEl = $state<HTMLDivElement | null>(null);

$effect(() => {
    chatboxStore.setChatboxAnchor(cardEl);
});

$effect(() => {
    const next = resolveModelSelection(
        availableModels,
        chatboxStore.model,
        isModelsLoading,
    );
    if (next !== chatboxStore.model) chatboxStore.setModel(next);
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

setChatboxContext({
    get showSettings() {
        return showSettings;
    },
    setShowSettings: (v) => {
        showSettings = v;
    },
    get models() {
        return availableModels;
    },
    get isModelsLoading() {
        return isModelsLoading;
    },
    get loadModels() {
        return loadModels;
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
    const modelSettings = { ...chatboxStore.getModelSettings(model.value) };
    if (!model.reasoning) delete modelSettings[REASONING_KEY];
    const args: ChatboxSubmitArgs = {
        prompt: chatboxStore.prompt.trim(),
        model: model.value,
        modelSettings,
    };
    isSubmitPending = true;
    try {
        if (onSubmit) await onSubmit(args);
        chatboxStore.setPrompt("");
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

function handleEnter() {
    if (canSubmit) submit();
}
</script>

<div class="pointer-events-none absolute inset-x-0 bottom-0 z-10">
    {#if chatboxStore.followButtonVisible}
        <div
            transition:fly={{ y: 12, duration: 200, easing: cubicOut }}
            class="flex justify-center"
        >
            <Button
                variant="outline"
                size="sm"
                onclick={() => chatboxStore.followAgentHandler?.()}
                class="pointer-events-auto rounded-full bg-background/90 shadow-lg backdrop-blur"
            >
                <Icon icon="fa6-solid:arrow-down" class="size-3.5" />
                Follow agent
            </Button>
        </div>
    {/if}
    <div bind:clientHeight={chatboxStore.chatboxHeight}>
        <PromptComposer
            bind:cardEl
            class="[&_.composer-card]:pointer-events-auto"
        >
            {#snippet statusBar()}
                <ChatStatusBar
                    {isThinking}
                    {isSaved}
                    {error}
                    onShowError={() => (errorDialogOpen = true)}
                />
            {/snippet}
            <PromptInputRow>
                <MarkdownEditor
                    value={chatboxStore.prompt}
                    onChange={(md) => chatboxStore.setPrompt(md)}
                    onEnter={handleEnter}
                    disabled={isPending}
                    {placeholder}
                    autofocus
                    class="min-w-0 grow self-stretch px-1 pt-2"
                />
                <PromptSubmitButton
                    loading={isSubmitPending}
                    streaming={isStreaming}
                    disabled={!canSubmit}
                    label="Send prompt"
                    onclick={submit}
                    {onStop}
                />
            </PromptInputRow>
            <!-- Settings row -->
            {#if showSettings}
                <ChatboxSettings {enhance} {isPending} {isEnhancePending} />
            {/if}
        </PromptComposer>
    </div>
</div>

<ErrorDialog bind:open={errorDialogOpen} error={errorValue} />
