<script lang="ts">
import Icon from "@iconify/svelte";
import { Button } from "@lerpz/ui";
import type { Snippet } from "svelte";

let {
    href,
    variant,
    class: className,
    children,
}: {
    href: string;
    variant: "outline" | "ghost";
    class?: string;
    children: Snippet;
} = $props();
</script>

<Button
    {href}
    {variant}
    class={className}
    target="_blank"
    rel="noopener noreferrer"
>
    {@render children()}
    <Icon
        icon="fa6-solid:arrow-up-right-from-square"
        class="size-3.5"
        aria-hidden="true"
    />
    <span class="sr-only">(opens in a new tab)</span>
</Button>
