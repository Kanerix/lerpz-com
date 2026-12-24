<script lang="ts">
import PromptSettingsMenu from "$lib/components/prompt/PromptSettingsMenu.svelte";
import ClapperAspectRatio from "./ClapperAspectRatio.svelte";
import ClapperDuration from "./ClapperDuration.svelte";
import { clapperStore } from "./clapper.store.svelte.js";
import { getClapperContext } from "./clapper-context.svelte.js";

let { isPending }: { isPending: boolean } = $props();

const clapper = getClapperContext();
</script>

<PromptSettingsMenu
    label="Video settings"
    models={clapper.models}
    model={clapperStore.model}
    isModelsLoading={clapper.isModelsLoading}
    disabled={isPending}
    onModelChange={(model) => clapperStore.setModel(model)}
    onReset={() => clapperStore.resetInput()}
>
    <div class="flex flex-col gap-1">
        <div class="flex items-center justify-between gap-2 px-3">
            <span class="text-sm">Aspect ratio</span>
            <ClapperAspectRatio disabled={isPending} />
        </div>
        <div class="flex items-center justify-between gap-2 px-3">
            <span class="text-sm">Clip duration</span>
            <ClapperDuration disabled={isPending} />
        </div>
    </div>
</PromptSettingsMenu>
