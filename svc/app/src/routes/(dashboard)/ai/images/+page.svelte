<script lang="ts">
import Icon from "@iconify/svelte";
import { ProductArtwork } from "@lerpz/ui";
import { getAiContext } from "$lib/ai/context.svelte.js";
import Easel from "$lib/components/easel/Easel.svelte";

const ai = getAiContext();
let composerHeight = $state(0);
const docked = $derived(
    Boolean(ai.generatedImage || ai.isImageLoading || ai.imageError),
);
</script>

<div class="relative h-full overflow-hidden">
    <div
        class="mx-auto flex h-full min-h-0 w-full max-w-5xl flex-col items-center overflow-y-auto px-4"
        style:padding-bottom={docked ? `${composerHeight}px` : "0px"}
    >
        {#if ai.generatedImage}
            <img
                src={ai.generatedImage}
                alt="AI-generated visual"
                class="enter border-border/60 my-auto max-h-[60vh] max-w-full rounded-2xl border object-contain shadow-lg"
            >
        {:else if ai.isImageLoading}
            <div
                role="status"
                aria-live="polite"
                class="enter border-border bg-card relative my-auto flex w-full max-w-xl flex-col items-center gap-4 rounded-3xl border p-6 sm:p-8"
            >
                <ProductArtwork scene="image-processing" class="h-24 w-full" />
                <div class="flex items-center gap-3 text-sm font-medium">
                    <Icon
                        icon="fa6-solid:spinner"
                        class="text-primary size-4 animate-spin"
                    />
                    Creating your image
                </div>
                <p class="text-muted-foreground text-center text-sm">
                    Your image will appear here when it is ready.
                </p>
            </div>
        {/if}
    </div>

    <Easel
        {docked}
        bind:height={composerHeight}
        onSubmit={async (args) => {
            ai.startImage(args.prompt, {
                model: args.model,
                amount: args.count,
            });
        }}
        onEnhance={ai.enhanceImage}
        isGenerating={ai.isImageLoading}
        error={ai.imageError}
        models={ai.models}
        isModelsLoading={ai.isModelsLoading}
    />
</div>
