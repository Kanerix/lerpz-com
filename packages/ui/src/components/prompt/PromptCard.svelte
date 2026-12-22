<script lang="ts">
import type { Snippet } from "svelte";
import { cn } from "../../lib/utils.js";
import Card from "../card/Card.svelte";
import CardContent from "../card/CardContent.svelte";

// The shell carries the focus ring for its text editors.
let {
    class: className = "",
    children,
}: { class?: string; children?: Snippet } = $props();
</script>

<Card
    class={cn(
        "composer-card rounded-3xl border-border bg-card text-card-foreground shadow-lg",
        "transition-[border-color,box-shadow] focus-within:border-ring/60 focus-within:ring-[3px] focus-within:ring-ring/20",
        className,
    )}
>
    <CardContent class="flex flex-col gap-3 p-4 sm:p-5">
        {@render children?.()}
    </CardContent>
</Card>
