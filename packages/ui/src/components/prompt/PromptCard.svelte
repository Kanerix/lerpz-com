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
        "composer-card border-border bg-card text-card-foreground rounded-3xl shadow-lg",
        "focus-within:border-ring/60 focus-within:ring-ring/20 transition-[border-color,box-shadow] focus-within:ring-[3px]",
        className,
    )}
>
    <CardContent class="flex flex-col gap-3 p-4 sm:p-5">
        {@render children?.()}
    </CardContent>
</Card>
