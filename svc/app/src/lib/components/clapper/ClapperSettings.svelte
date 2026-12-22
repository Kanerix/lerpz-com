<script lang="ts">
import { notifyPromptEnhanced } from "$lib/ai/enhance.js";
import ModelSelector from "$lib/components/model-selector/ModelSelector.svelte";
import { EnhanceButton } from "$lib/components/prompt/index.js";
import ClapperAspectRatio from "./ClapperAspectRatio.svelte";
import ClapperDuration from "./ClapperDuration.svelte";
import { clapperStore } from "./clapper.store.svelte.js";
import { getClapperContext } from "./clapper-context.svelte.js";

let {
    enhance,
    isPending,
    isEnhancePending,
}: {
    enhance?: (prompt: string) => Promise<string>;
    isPending: boolean;
    isEnhancePending: boolean;
} = $props();

const clapper = getClapperContext();

async function handleEnhance() {
    const original = clapperStore.prompt;
    if (!original.trim() || !enhance) return;
    const newPrompt = await enhance(original);
    if (newPrompt === original) return;
    clapperStore.setPrompt(newPrompt);
    notifyPromptEnhanced(() => clapperStore.setPrompt(original));
}
</script>

<div class="flex flex-wrap items-center gap-2">
    <ModelSelector
        disabled={isPending}
        models={clapper.models}
        isModelsLoading={clapper.isModelsLoading}
        value={clapperStore.model}
        onSelect={(value) => clapperStore.setModel(value)}
        getAnchorRect={() =>
            clapperStore.clapperAnchor?.getBoundingClientRect() ?? null}
    />
    <ClapperAspectRatio disabled={isPending} />
    <ClapperDuration disabled={isPending} />

    <!-- Enhance -->
    <div class="ml-auto">
        <EnhanceButton
            loading={isEnhancePending}
            disabled={isPending || !clapperStore.prompt.trim() || !enhance}
            onclick={handleEnhance}
        />
    </div>
</div>
