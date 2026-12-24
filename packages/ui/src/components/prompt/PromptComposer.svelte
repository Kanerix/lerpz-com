<script lang="ts">
import { onMount, type Snippet } from "svelte";
import { cn } from "../../lib/utils.js";
import PromptCard from "./PromptCard.svelte";

// Shared shell that gives every prompt composer (chat, image, video) the same
// entrance animation, width and card sizing. Consumers supply the status bar,
// an optional overlay (e.g. a floating "follow" button) and the card contents.
let {
    class: className = "",
    cardEl = $bindable(null),
    statusBar,
    overlay,
    children,
}: {
    class?: string;
    /**
     * The card element, exposed so consumers can anchor popovers to it or
     * observe its size.
     */
    cardEl?: HTMLDivElement | null;
    /** Status line rendered above the card (errors, saved, busy quotes …). */
    statusBar?: Snippet;
    /** Optional content layered over the card (e.g. a floating button). */
    overlay?: Snippet;
    /** The card contents (input row + settings). */
    children?: Snippet;
} = $props();

// Gate rendering on mount so the entrance plays on first paint.
let mounted = $state(false);
let dragActive = $state(false);

function handleDragEnter(event: DragEvent) {
    if (event.dataTransfer?.types.includes("text/plain")) dragActive = true;
}

function handleDragLeave(event: DragEvent) {
    const target = event.relatedTarget;
    if (target instanceof Node && cardEl?.contains(target)) return;
    dragActive = false;
}
onMount(() => {
    mounted = true;
});
</script>

{#if mounted}
    <div class={cn("enter mx-auto w-full max-w-5xl p-3 sm:p-4", className)}>
        {@render statusBar?.()}
        <!-- biome-ignore lint/a11y/useSemanticElements: card container binds HTMLDivElement across callers. -->
        <div
            bind:this={cardEl}
            class="relative"
            role="group"
            aria-label="Prompt composer"
            ondragenter={handleDragEnter}
            ondragleave={handleDragLeave}
            ondrop={() => (dragActive = false)}
            ondragend={() => (dragActive = false)}
        >
            {@render overlay?.()}
            <PromptCard
                class={dragActive ? "border-ring ring-ring/20 ring-[3px]" : ""}
            >
                {@render children?.()}
            </PromptCard>
        </div>
    </div>
{/if}
