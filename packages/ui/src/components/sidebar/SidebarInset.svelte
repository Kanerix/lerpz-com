<script lang="ts">
import type { Snippet } from "svelte";
import { cn } from "../../lib/utils.js";

let { children }: { children?: Snippet } = $props();
</script>

<div
    data-slot="sidebar-inset"
    class={cn(
        "relative flex h-screen min-w-0 flex-1 flex-col overflow-hidden",
        "bg-background",
    )}
>
    {@render children?.()}
</div>
