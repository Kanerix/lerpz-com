<script lang="ts">
import type { Model } from "$lib/ai/models.svelte.js";
import { chatboxStore } from "$lib/components/chatbox/chatbox.store.svelte.js";
import { REASONING_KEY } from "$lib/components/model-selector/reasoning.js";
import PromptSettingsMenu from "$lib/components/prompt/PromptSettingsMenu.svelte";
import { getChatboxContext } from "./chatbox-context.svelte.js";

let { isPending }: { isPending: boolean } = $props();
const chatbox = getChatboxContext();
</script>

<PromptSettingsMenu
    label="Chat settings"
    disabled={isPending}
    models={chatbox.models}
    isModelsLoading={chatbox.isModelsLoading}
    model={chatboxStore.model}
    onModelChange={(value) => chatboxStore.setModel(value)}
    onReset={() => chatboxStore.resetInput()}
    getReasoningLevel={(model: Model) =>
        chatboxStore.getModelSetting(model.value ?? undefined, REASONING_KEY)}
    onReasoningChange={(model: Model, level) => {
        if (model.value)
            chatboxStore.setModelSetting(model.value, REASONING_KEY, level);
    }}
/>
