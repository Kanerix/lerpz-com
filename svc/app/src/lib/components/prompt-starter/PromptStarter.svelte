<script lang="ts">
import Icon from "@iconify/svelte";
import { Button, ProductArtwork } from "@lerpz/ui";
import { cn } from "@lerpz/ui/lib/utils";
import ModelAvatar from "$lib/components/avatar/ModelAvatar.svelte";

import type { PromptExample } from "./prompt-starter.js";

let {
    provider = null,
    title,
    description,
    examples,
    onSelect,
    scene,
    label = "A little room to think",
    class: className,
}: {
    provider?: string | null;
    title: string;
    description: string;
    examples: PromptExample[];
    onSelect: (prompt: string) => void;
    scene: "chat-thinking" | "image-composition" | "video-keyframes";
    label?: string;
    class?: string;
} = $props();
</script>

<div
    class={cn(
        "enter flex w-full min-w-0 flex-col items-center px-4 py-2 text-center",
        className,
    )}
>
    <div
        class="my-auto flex w-full max-w-3xl shrink-0 flex-col items-center gap-4"
    >
        <div
            class="relative isolate flex w-full flex-col items-center gap-2 sm:gap-4"
        >
            <div
                aria-hidden="true"
                class="pointer-events-none relative h-16 w-48 max-w-full overflow-hidden sm:h-20 sm:w-56"
            >
                <ProductArtwork
                    {scene}
                    class="absolute inset-0 h-full w-full"
                />
            </div>
            <p class="section-label">{label}</p>
            <h2
                class="max-w-2xl text-xl font-semibold tracking-tight sm:text-2xl"
            >
                {title}
            </h2>
            <p
                class="max-w-lg text-sm leading-relaxed text-muted-foreground sm:text-base"
            >
                {description}
            </p>
        </div>
        <div class="grid w-full gap-2 sm:grid-cols-2">
            {#each examples as example (example.title)}
                <Button
                    variant="outline"
                    onclick={() => onSelect(example.prompt)}
                    class="surface-interactive group h-auto min-w-0 flex-col items-stretch gap-1 whitespace-normal rounded-xl border-border/70 bg-card px-3 py-2 text-left"
                >
                    <span class="flex items-center gap-2 text-sm font-medium">
                        <span
                            class="flex size-6 shrink-0 items-center justify-center rounded-lg bg-muted text-muted-foreground"
                        >
                            <Icon icon={example.icon} class="size-3.5" />
                        </span>
                        <span class="flex-1">{example.title}</span>
                        <Icon
                            icon="fa6-solid:arrow-right"
                            class="size-3 text-muted-foreground"
                        />
                    </span>
                    <span
                        class="max-sm:sr-only [@media(max-height:740px)]:sr-only text-xs font-normal leading-5 text-muted-foreground"
                        >{example.prompt}</span
                    >
                </Button>
            {/each}
        </div>
        <div class="flex items-center gap-2 text-xs text-muted-foreground">
            <ModelAvatar {provider} />
            <span>Pick a starting point, then make it yours.</span>
        </div>
    </div>
</div>
