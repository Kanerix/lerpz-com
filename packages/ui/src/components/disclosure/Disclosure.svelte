<script lang="ts">
import type { Snippet } from "svelte";
import { cn } from "../../lib/utils.js";

let {
    label,
    open = $bindable(false),
    children,
    class: className,
}: {
    label: string;
    open?: boolean;
    children: Snippet;
    class?: string;
} = $props();
</script>

<details
    bind:open
    data-slot="disclosure"
    class={cn("disclosure min-w-0 rounded-xl border border-border", className)}
>
    <summary
        class="flex min-h-11 cursor-pointer items-center gap-3 rounded-[inherit] p-6 text-base leading-normal font-medium focus-visible:outline-2 focus-visible:-outline-offset-4 focus-visible:outline-ring"
    >
        <span data-slot="disclosure-label" class="min-w-0 flex-1 wrap-anywhere"
            >{label}</span
        >
    </summary>
    <div data-slot="disclosure-content" class="min-w-0 px-6 pb-6">
        {@render children()}
    </div>
</details>

<style>
summary {
    list-style: none;
}

summary::-webkit-details-marker {
    display: none;
}

summary::before {
    content: "";
    flex-shrink: 0;
    border-block: 0.25rem solid transparent;
    border-inline-start: 0.375rem solid currentColor;
    transition: transform var(--duration-fast) var(--ease-out);
}

.disclosure[open] > summary::before {
    transform: rotate(90deg);
}

.disclosure:dir(rtl)[open] > summary::before {
    transform: rotate(-90deg);
}
</style>
