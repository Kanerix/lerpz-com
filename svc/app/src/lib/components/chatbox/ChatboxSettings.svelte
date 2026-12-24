<script lang="ts">
import { notifyPromptEnhanced } from "$lib/ai/enhance.js";

import { chatboxStore } from "$lib/components/chatbox/chatbox.store.svelte.js";

import { EnhanceButton } from "$lib/components/prompt/index.js";

let {
    enhance,
    isPending,
    isEnhancePending,
}: {
    enhance?: (prompt: string) => Promise<string>;
    isPending: boolean;
    isEnhancePending: boolean;
} = $props();

async function handleEnhance() {
    const original = chatboxStore.prompt;
    if (!original.trim() || !enhance) return;
    const newPrompt = await enhance(original);
    if (newPrompt === original) return;
    chatboxStore.setPrompt(newPrompt);
    notifyPromptEnhanced(() => chatboxStore.setPrompt(original));
}
</script>

<div class="flex items-center gap-1">
    <EnhanceButton
        class="size-9 rounded-lg text-muted-foreground pointer-coarse:size-11"
        loading={isEnhancePending}
        disabled={isPending || !chatboxStore.prompt.trim() || !enhance}
        onclick={handleEnhance}
    />
</div>
