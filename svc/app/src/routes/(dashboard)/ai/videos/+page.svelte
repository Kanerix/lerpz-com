<script lang="ts">
import { onDestroy } from "svelte";
import { getAiContext } from "$lib/ai/context.svelte.js";
import Clapper from "$lib/components/clapper/Clapper.svelte";
import { clapperStore } from "$lib/components/clapper/clapper.store.svelte.js";
import type { ClapperSubmitArgs } from "$lib/components/clapper/clapper-context.svelte.js";
import VideoStage from "$lib/components/video-stage/VideoStage.svelte";

const ai = getAiContext();

let lastArgs = $state<ClapperSubmitArgs | null>(null);
let composerHeight = $state(0);
const docked = $derived(
    Boolean(ai.generatedVideo || ai.isVideoLoading || ai.videoError),
);

function generate(args: ClapperSubmitArgs) {
    lastArgs = args;
    ai.startVideo(args.prompt, {
        model: args.model,
        aspectRatio: args.aspectRatio,
        duration: args.duration,
    });
}

const retry = $derived.by(() => {
    const args = lastArgs;
    return args ? () => generate(args) : undefined;
});

onDestroy(() => ai.backgroundVideo());
</script>

<div class="relative h-full overflow-hidden">
    <div
        class="mx-auto flex h-full min-h-0 w-full max-w-5xl flex-col items-center overflow-y-auto px-4"
        style:padding-bottom={docked ? `${composerHeight}px` : "0px"}
    >
        {#if docked}
            <VideoStage
                class="h-auto min-h-64 w-full grow py-4"
                video={ai.generatedVideo}
                isLoading={ai.isVideoLoading}
                isBackgrounded={ai.isVideoBackgrounded}
                startedAt={ai.videoStartedAt}
                error={ai.videoError}
                aspectRatio={clapperStore.aspectRatio}
                onRetry={retry}
                onDismiss={ai.resetVideo}
                onBackground={ai.backgroundVideo}
                onForeground={ai.foregroundVideo}
            />
        {/if}
    </div>

    <Clapper
        {docked}
        bind:height={composerHeight}
        onSubmit={async (args) => generate(args)}
        onEnhance={ai.enhanceVideo}
        isGenerating={ai.isVideoLoading}
        error={ai.videoError}
        models={ai.models}
        isModelsLoading={ai.isModelsLoading}
    />
</div>
