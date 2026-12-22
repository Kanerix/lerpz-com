<script lang="ts">
import Icon from "@iconify/svelte";
import { Button, Typewriter } from "@lerpz/ui";
import { slide } from "$lib/utils/transitions.js";
import Markdown from "./Markdown.svelte";

let {
    reasoning = "",
    streaming = false,
}: {
    reasoning: string;
    streaming?: boolean;
} = $props();

let userToggled = $state<boolean | null>(null);
const open = $derived(userToggled ?? streaming);

const contentId = `thinking-${Math.random().toString(36).slice(2)}`;
</script>

<div class="flex flex-col text-muted-foreground">
    <Button
        variant="ghost"
        size="xs"
        onclick={() => (userToggled = !open)}
        aria-expanded={open}
        aria-controls={contentId}
        class="w-fit gap-2 rounded-md font-medium text-muted-foreground"
    >
        <Icon icon="fa6-solid:lightbulb" class="size-3.5" />
        <span>{streaming ? "Thinking…" : "View reasoning"}</span>
        <Icon
            icon="fa6-solid:chevron-down"
            class="size-3 transition-transform duration-200 {open
                ? "rotate-180"
                : ""}"
        />
    </Button>

    {#if open}
        <div
            id={contentId}
            transition:slide={{ duration: 200 }}
            class="border-l-2 border-border ml-4 pl-4 py-2 text-sm leading-relaxed"
        >
            <Typewriter text={reasoning} animate={streaming}>
                {#snippet children(revealed)}
                    <Markdown content={revealed} />
                {/snippet}
            </Typewriter>
        </div>
    {/if}
</div>
