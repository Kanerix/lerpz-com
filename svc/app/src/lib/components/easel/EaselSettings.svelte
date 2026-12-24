<script lang="ts">
import Icon from "@iconify/svelte";
import { cn } from "@lerpz/ui/lib/utils";
import PromptSettingsMenu from "$lib/components/prompt/PromptSettingsMenu.svelte";
import EaselAspectRatio from "./EaselAspectRatio.svelte";
import {
    easelStore,
    MAX_IMAGE_COUNT,
    MIN_IMAGE_COUNT,
} from "./easel.store.svelte.js";
import { getEaselContext } from "./easel-context.svelte.js";

let { isPending }: { isPending: boolean } = $props();

const easel = getEaselContext();
</script>

<PromptSettingsMenu
    label="Image settings"
    disabled={isPending}
    models={easel.models}
    isModelsLoading={easel.isModelsLoading}
    model={easelStore.model}
    onModelChange={(value) => easelStore.setModel(value)}
    onReset={() => easelStore.resetInput()}
>
    {#snippet children()}
        <div class="flex flex-col gap-2 px-3 py-2">
            <div class="flex items-center justify-between gap-2">
                <span class="text-sm">Aspect ratio</span>
                <EaselAspectRatio disabled={isPending} />
            </div>
            <div class="flex items-center justify-between gap-2">
                <span class="text-sm">Number of images</span>
                <fieldset
                    class="border-border inline-flex min-h-9 items-center gap-1 rounded-4xl border px-1"
                    aria-label="Number of images"
                >
                    <button
                        type="button"
                        class={cn(
                            "flex size-7 cursor-pointer items-center justify-center rounded-full transition-colors pointer-coarse:size-11",
                            "text-muted-foreground hover:bg-accent hover:text-accent-foreground focus-visible:ring-ring/50 focus-visible:ring-[3px]",
                            "disabled:pointer-events-none disabled:opacity-40",
                        )}
                        aria-label="Fewer images"
                        disabled={isPending ||
                            easelStore.count <= MIN_IMAGE_COUNT}
                        onclick={() =>
                            easelStore.setCount(easelStore.count - 1)}
                    >
                        <Icon icon="fa6-solid:minus" class="size-3" />
                    </button>
                    <span
                        class="flex items-center gap-1 px-1 text-sm tabular-nums"
                    >
                        <Icon
                            icon="fa6-regular:images"
                            class="text-muted-foreground size-3.5"
                        />
                        {easelStore.count}
                    </span>
                    <button
                        type="button"
                        class={cn(
                            "flex size-7 cursor-pointer items-center justify-center rounded-full transition-colors pointer-coarse:size-11",
                            "text-muted-foreground hover:bg-accent hover:text-accent-foreground focus-visible:ring-ring/50 focus-visible:ring-[3px]",
                            "disabled:pointer-events-none disabled:opacity-40",
                        )}
                        aria-label="More images"
                        disabled={isPending ||
                            easelStore.count >= MAX_IMAGE_COUNT}
                        onclick={() =>
                            easelStore.setCount(easelStore.count + 1)}
                    >
                        <Icon icon="fa6-solid:plus" class="size-3" />
                    </button>
                </fieldset>
            </div>
        </div>
    {/snippet}
</PromptSettingsMenu>
