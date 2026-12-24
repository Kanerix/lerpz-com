<script lang="ts">
import Icon from "@iconify/svelte";
import { BrandMark, Button, PromptComposer, PromptInputRow } from "@lerpz/ui";
import { tick } from "svelte";
import { cubicOut } from "svelte/easing";
import { resolveModelSelection } from "$lib/ai/model-provider.js";
import { filterModelsByModality, type Model } from "$lib/ai/models.svelte.js";
import { msalStore } from "$lib/auth/msal.svelte.js";
import { chatboxStore } from "$lib/components/chatbox/chatbox.store.svelte.js";
import { ErrorDialog } from "$lib/components/error-dialog/index.js";
import { REASONING_KEY } from "$lib/components/model-selector/reasoning.js";
import { PromptSubmitButton } from "$lib/components/prompt/index.js";
import { fly } from "$lib/utils/transitions.js";
import ChatboxMenu from "./ChatboxMenu.svelte";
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
    hasMessages = false,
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
    hasMessages?: boolean;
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
const docked = $derived(hasMessages || isSubmitPending || isStreaming);
const showStarters = $derived(!docked && chatboxStore.prompt.length === 0);
const firstName = $derived(
    msalStore.activeAccount?.name?.trim().split(/\s+/)[0],
);

const starterPrompts = [
    {
        label: "Think through an idea",
        icon: "fa6-regular:lightbulb",
        prompt: "Help me think through an idea. Ask me questions to explore it.",
    },
    {
        label: "Explain a concept",
        icon: "fa6-solid:book-open",
        prompt: "Explain a concept clearly, with a practical example. Ask me what I want to learn.",
    },
    {
        label: "Draft a message",
        icon: "fa6-solid:pen",
        prompt: "Help me draft a message. Ask me who it is for and what I want to say.",
    },
    {
        label: "Plan the next steps",
        icon: "fa6-solid:list-check",
        prompt: "Help me break a task into manageable steps. Ask me what I want to achieve.",
    },
];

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
    if (chatboxStore.modelSelectionCleared) return;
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

async function selectStarter(prompt: string) {
    chatboxStore.setPrompt(prompt);
    await tick();
    cardEl?.querySelector<HTMLElement>('[role="textbox"]')?.focus();
}

function handleEnter() {
    if (canSubmit) submit();
}
</script>

<div
    class="chat-composer pointer-events-none absolute inset-x-0 z-10"
    data-docked={docked}
>
    {#if chatboxStore.followButtonVisible}
        <div
            transition:fly={{ y: 12, duration: 200, easing: cubicOut }}
            class="flex justify-center"
        >
            <Button
                variant="outline"
                size="sm"
                onclick={() => chatboxStore.followAgentHandler?.()}
                class="bg-background/90 pointer-events-auto rounded-full shadow-lg backdrop-blur"
            >
                <Icon icon="fa6-solid:arrow-down" class="size-3.5" />
                Follow agent
            </Button>
        </div>
    {/if}
    <div
        bind:clientHeight={chatboxStore.chatboxHeight}
        class="relative mx-auto w-full max-w-3xl"
    >
        <div
            class="chat-welcome absolute inset-x-0 bottom-[calc(100%-2.5rem)] flex flex-col items-start gap-4 px-6 sm:px-7"
            data-visible={!docked}
            aria-hidden={docked}
        >
            <BrandMark
                name="Lerpz AI"
                class="[&_[data-slot=brand-name]]:sr-only"
            />
            <h2 class="text-2xl font-medium tracking-tight sm:text-3xl">
                What’s on your mind{firstName ? `, ${firstName}` : ""}?
            </h2>
        </div>
        <PromptComposer
            bind:cardEl
            class="max-w-3xl [&_.composer-card]:pointer-events-auto [&_.composer-card]:rounded-2xl [&_.composer-card]:shadow-none [&_[data-slot=card-content]]:gap-0 [&_[data-slot=card-content]]:p-3"
        >
            {#snippet statusBar()}
                <ChatStatusBar
                    {isThinking}
                    {isSaved}
                    {error}
                    onShowError={() => (errorDialogOpen = true)}
                />
            {/snippet}
            <PromptInputRow class="items-center gap-2">
                {#if showSettings}
                    <ChatboxMenu {isPending} />
                {/if}
                <MarkdownEditor
                    value={chatboxStore.prompt}
                    onChange={(md) => chatboxStore.setPrompt(md)}
                    onEnter={handleEnter}
                    disabled={isPending}
                    {placeholder}
                    class="min-w-0 flex-1"
                    autofocus
                />
                <div class="ml-auto flex shrink-0 items-center gap-1">
                    {#if showSettings}
                        <ChatboxSettings
                            {enhance}
                            {isPending}
                            {isEnhancePending}
                        />
                    {/if}
                    <PromptSubmitButton
                        loading={isSubmitPending}
                        streaming={isStreaming}
                        disabled={!canSubmit}
                        label="Send prompt"
                        onclick={submit}
                        {onStop}
                        class="size-9 rounded-xl shadow-none pointer-coarse:size-11"
                    />
                </div>
            </PromptInputRow>
        </PromptComposer>
        <div
            class="chat-starters pointer-events-auto absolute inset-x-0 top-full flex max-h-[calc(50svh-6rem)] flex-col items-start gap-1 overflow-y-auto px-6 pt-2 sm:px-7"
            data-visible={showStarters}
            inert={!showStarters}
            aria-hidden={!showStarters}
        >
            {#each starterPrompts as starter (starter.label)}
                <Button
                    variant="ghost"
                    onclick={() => selectStarter(starter.prompt)}
                    class="text-muted-foreground min-h-9 w-full justify-start gap-3 px-2 py-2 text-left text-sm font-normal"
                >
                    <Icon
                        icon={starter.icon}
                        class="size-3.5"
                        aria-hidden="true"
                    />
                    {starter.label}
                </Button>
            {/each}
        </div>
    </div>
</div>

<ErrorDialog bind:open={errorDialogOpen} error={errorValue} />

<style>
.chat-composer {
    bottom: 50%;
    transform: translateY(50%);
    transition:
        bottom 450ms var(--ease-out),
        transform 450ms var(--ease-out);
}

.chat-composer[data-docked="true"] {
    bottom: 0;
    transform: translateY(0);
}

.chat-welcome,
.chat-starters {
    opacity: 0;
    transform: translateY(8px);
    visibility: hidden;
    transition:
        opacity 200ms var(--ease-out),
        transform 200ms var(--ease-out),
        visibility 0s 200ms;
}

[data-visible="true"] {
    opacity: 1;
    transform: translateY(0);
    visibility: visible;
    transition-delay: 0s;
}

@media (prefers-reduced-motion: reduce) {
    .chat-composer,
    .chat-welcome,
    .chat-starters {
        transition: none;
    }
}
</style>
