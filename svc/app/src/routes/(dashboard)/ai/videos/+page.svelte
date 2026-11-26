<script lang="ts">
import Icon from "@iconify/svelte";
import { Button } from "@lerpz/ui";
import { onDestroy } from "svelte";
import { getAiContext } from "$lib/ai/context.svelte.js";
import Clapper from "$lib/components/clapper/Clapper.svelte";
import { clapperStore } from "$lib/components/clapper/clapper.store.svelte.js";
import type { ClapperSubmitArgs } from "$lib/components/clapper/clapper-context.svelte.js";
import {
    type PromptExample,
    PromptStarter,
} from "$lib/components/prompt-starter/index.js";
import VideoStage from "$lib/components/video-stage/VideoStage.svelte";

const ai = getAiContext();

let lastArgs = $state<ClapperSubmitArgs | null>(null);

const selectedProvider = $derived(
    ai.models.find((model) => model.value === clapperStore.model)?.provider ??
        null,
);

const EXAMPLE_PROMPTS: PromptExample[] = [
    {
        icon: "fa6-solid:mountain-sun",
        title: "Set a scene",
        prompt: "Waves rolling onto a black sand beach at dusk, slow drifting camera.",
    },
    {
        icon: "fa6-solid:person-walking",
        title: "Follow the action",
        prompt: "A cyclist weaving through a neon lit city street in the rain.",
    },
    {
        icon: "fa6-solid:cube",
        title: "Show a product",
        prompt: "A wristwatch turning slowly on a stone plinth, studio lighting.",
    },
    {
        icon: "fa6-solid:wand-magic-sparkles",
        title: "Try an effect",
        prompt: "Ink drops blooming through clear water, close up macro shot.",
    },
];

function generate(args: ClapperSubmitArgs) {
    lastArgs = args;
    ai.startVideo(args.prompt, {
        model: args.model,
        aspectRatio: args.aspectRatio,
        duration: args.duration,
    });
}

onDestroy(() => ai.backgroundVideo());
</script>


<div class="mx-auto flex h-full min-h-0 w-full max-w-5xl flex-col overflow-y-auto">
  <div class="flex min-h-48 w-full grow shrink-0 flex-col px-4 pt-4">
    <div class="flex shrink-0 items-center justify-between gap-3 flex-wrap border-b border-border/60 pb-3">
      <h1 class="text-2xl font-semibold tracking-tight">Video studio</h1>
      <Button variant="ghost" size="sm" href="/ai/videos/gallery">
        <Icon icon="fa6-solid:film" class="size-3.5" />
        Your gallery
      </Button>
    </div>
    {#if !ai.generatedVideo && !ai.isVideoLoading && !ai.videoError}
      <div class="flex flex-1 flex-col">
        <PromptStarter
          class="my-auto shrink-0"
          provider={selectedProvider}
          scene="video-keyframes"
          label="An idea in motion"
          title="Make the next scene."
          description="Describe a moment, the movement, and the mood. Turn your starting point into a short video."
          examples={EXAMPLE_PROMPTS}
          onSelect={(prompt) => clapperStore.setPrompt(prompt)}
        />
      </div>
    {:else}
    <VideoStage
      class="h-auto min-h-64 grow py-4"
      video={ai.generatedVideo}
      isLoading={ai.isVideoLoading}
      isBackgrounded={ai.isVideoBackgrounded}
      startedAt={ai.videoStartedAt}
      error={ai.videoError}
      aspectRatio={clapperStore.aspectRatio}
      onRetry={lastArgs ? () => generate(lastArgs!) : undefined}
      onDismiss={ai.resetVideo}
      onBackground={ai.backgroundVideo}
      onForeground={ai.foregroundVideo}
    />
    {/if}
  </div>

  <Clapper
    class="shrink-0"
    onSubmit={async (args) => generate(args)}
    onEnhance={ai.enhanceVideo}
    isGenerating={ai.isVideoLoading}
    error={ai.videoError}
    models={ai.models}
    isModelsLoading={ai.isModelsLoading}
  />
</div>
