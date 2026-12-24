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

<div class="text-muted-foreground flex flex-col">
    <Button
        variant="ghost"
        size="xs"
        onclick={() => (userToggled = !open)}
        aria-expanded={open}
        aria-controls={contentId}
        class="text-muted-foreground grid w-fit grid-cols-[1.5rem_auto_1.5rem] gap-3 rounded-md px-0 font-medium"
    >
        <Icon icon="fa6-solid:lightbulb" class="size-3.5 justify-self-center" />
        <span>{streaming ? "Thinking…" : "View reasoning"}</span>
        <Icon
            icon="fa6-solid:chevron-down"
            class="size-3 justify-self-center transition-transform duration-200 {open
                ? "rotate-180"
                : ""}"
        />
    </Button>

    {#if open}
        <div
            id={contentId}
            transition:slide={{ duration: 200 }}
            class="grid grid-cols-[1.5rem_minmax(0,1fr)] gap-3 py-2 text-sm leading-relaxed"
        >
            <div aria-hidden="true" class="flex justify-center">
                <span
                    class="bg-border w-0.5 translate-x-px self-stretch"
                ></span>
            </div>
            <div class="min-w-0">
                <Typewriter text={reasoning} animate={streaming}>
                    {#snippet children(revealed)}
                        <Markdown content={revealed} />
                    {/snippet}
                </Typewriter>
            </div>
        </div>
    {/if}
</div>
