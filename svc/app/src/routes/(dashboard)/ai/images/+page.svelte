<script lang="ts">
import Icon from "@iconify/svelte";
import { Button, ProductArtwork } from "@lerpz/ui";
import { getAiContext } from "$lib/ai/context.svelte.js";
import Easel from "$lib/components/easel/Easel.svelte";
import { easelStore } from "$lib/components/easel/easel.store.svelte.js";

import type { PromptExample } from "$lib/components/prompt-starter/index.js";
import { PromptStarter } from "$lib/components/prompt-starter/index.js";

const ai = getAiContext();

const selectedProvider = $derived(
    ai.models.find((m) => m.value === easelStore.model)?.provider ?? null,
);

const EXAMPLE_PROMPTS: PromptExample[] = [
    {
        icon: "fa6-solid:mountain-sun",
        title: "Set a scene",
        prompt: "A misty pine forest at sunrise, soft light through the trees.",
    },
    {
        icon: "fa6-solid:palette",
        title: "Pick a style",
        prompt: "A city skyline in flat vector art, bold shapes and few colours.",
    },
    {
        icon: "fa6-solid:box",
        title: "Shoot a product",
        prompt: "A matte ceramic coffee cup on a concrete table, studio lighting.",
    },
    {
        icon: "fa6-solid:user-astronaut",
        title: "Draw a character",
        prompt: "A friendly robot librarian sorting books, warm storybook style.",
    },
];
</script>


<div class="mx-auto flex h-full min-h-0 w-full max-w-5xl flex-col overflow-y-auto">
  <div class="flex min-h-48 grow shrink-0 flex-col px-4 pt-4">
    <div class="flex shrink-0 items-center justify-between gap-3 flex-wrap border-b border-border/60 pb-3">
      <h1 class="text-2xl font-semibold tracking-tight">Image studio</h1>
      <Button variant="ghost" size="sm" href="/ai/images/gallery">
        <Icon icon="fa6-regular:images" class="size-3.5" />
        Your gallery
      </Button>
    </div>
    <div class="my-auto flex shrink-0 flex-col items-center justify-center py-4">
    {#if ai.generatedImage}
      <img
        src={ai.generatedImage}
        alt="AI-generated visual"
        class="enter max-h-[60vh] max-w-full rounded-2xl border border-border/60 object-contain shadow-lg"
      />
    {:else if ai.isImageLoading}
      <div role="status" aria-live="polite" class="enter relative flex w-full max-w-xl flex-col items-center gap-4 rounded-3xl border border-border bg-card p-6 sm:p-8">
              <ProductArtwork scene="image-processing" class="h-24 w-full" />
              <div class="flex items-center gap-3 text-sm font-medium">
                <Icon icon="fa6-solid:spinner" class="size-4 animate-spin text-primary" />
                Creating your image
              </div>
              <p class="text-center text-sm text-muted-foreground">Your image will appear here when it is ready.</p>
            </div>
    {:else}
      <PromptStarter
        provider={selectedProvider}
        scene="image-composition"
        label="Give an idea a shape"
        title="What do you picture?"
        description="Set the scene, choose a style, and bring it to life. Finished images are saved to your gallery."
        examples={EXAMPLE_PROMPTS}
        onSelect={(prompt) => easelStore.setPrompt(prompt)}
      />
    {/if}
    </div>
  </div>

  <Easel
    class="shrink-0"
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
