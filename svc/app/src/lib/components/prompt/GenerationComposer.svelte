<script lang="ts">
import { BrandMark, PromptComposer } from "@lerpz/ui";
import { cn } from "@lerpz/ui/lib/utils";
import type { Snippet } from "svelte";

let {
    title,
    docked = false,
    showSuggestions = true,
    statusBar,
    suggestions,
    children,
    cardEl = $bindable<HTMLDivElement | null>(null),
    height = $bindable(0),
    class: className,
}: {
    title: string;
    docked?: boolean;
    showSuggestions?: boolean;
    statusBar?: Snippet;
    suggestions?: Snippet;
    children?: Snippet;
    cardEl?: HTMLDivElement | null;
    height?: number;
    class?: string;
} = $props();
</script>

<div
    class={cn(
        "generation-composer pointer-events-none absolute inset-x-0 z-10",
        className,
    )}
    data-docked={docked}
>
    <div bind:clientHeight={height} class="relative mx-auto w-full max-w-3xl">
        <div
            class="generation-intro absolute inset-x-0 bottom-[calc(100%-2.5rem)] flex flex-col items-start gap-4 px-6 sm:px-7"
            data-visible={!docked}
            aria-hidden={docked}
        >
            <BrandMark
                name="Lerpz AI"
                class="[&_[data-slot=brand-name]]:sr-only"
            />
            <h2 class="text-2xl font-medium tracking-tight sm:text-3xl">
                {title}
            </h2>
        </div>
        <PromptComposer
            bind:cardEl
            {statusBar}
            class="max-w-3xl [&_.composer-card]:pointer-events-auto [&_.composer-card]:rounded-2xl [&_.composer-card]:shadow-none [&_[data-slot=card-content]]:gap-0 [&_[data-slot=card-content]]:p-3"
        >
            {@render children?.()}
        </PromptComposer>
        {#if suggestions}
            <div
                class="generation-intro pointer-events-auto absolute inset-x-0 top-full flex max-h-[calc(50svh-6rem)] flex-col items-start gap-1 overflow-y-auto px-6 pt-2 sm:px-7"
                data-visible={!docked && showSuggestions}
                inert={docked || !showSuggestions}
                aria-hidden={docked || !showSuggestions}
            >
                {@render suggestions()}
            </div>
        {/if}
    </div>
</div>

<style>
.generation-composer {
    bottom: 50%;
    transform: translateY(50%);
    transition:
        bottom 450ms var(--ease-out),
        transform 450ms var(--ease-out);
}

.generation-composer[data-docked="true"] {
    bottom: 0;
    transform: translateY(0);
}

.generation-intro {
    opacity: 0;
    transform: translateY(8px);
    visibility: hidden;
    transition:
        opacity 200ms var(--ease-out),
        transform 200ms var(--ease-out),
        visibility 0s 200ms;
}

.generation-intro[data-visible="true"] {
    opacity: 1;
    transform: translateY(0);
    visibility: visible;
    transition-delay: 0s;
}

@media (prefers-reduced-motion: reduce) {
    .generation-composer,
    .generation-intro {
        transition: none;
    }
}
</style>
