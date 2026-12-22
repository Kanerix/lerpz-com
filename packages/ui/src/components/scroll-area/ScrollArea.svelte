<script lang="ts">
import type { Snippet } from "svelte";
import { cn } from "../../lib/utils.js";

let {
    class: className = "",
    orientation = "both",
    viewportRef = $bindable(null),
    children,
}: {
    class?: string;
    orientation?: "vertical" | "horizontal" | "both";
    viewportRef?: HTMLDivElement | null;
    children?: Snippet;
} = $props();
</script>

<div data-slot="scroll-area" class={cn("relative overflow-hidden", className)}>
    <!-- svelte-ignore a11y_no_noninteractive_tabindex (Native scroll viewports need keyboard focus for arrow and page scrolling.) -->
    <div
        bind:this={viewportRef}
        data-slot="scroll-area-viewport"
        tabindex="0"
        class={cn(
            "size-full rounded-[inherit] focus-visible:outline-2 focus-visible:-outline-offset-2 focus-visible:outline-ring",
            orientation === "vertical"
                ? "overflow-x-hidden overflow-y-auto"
                : orientation === "horizontal"
                  ? "overflow-x-auto overflow-y-hidden"
                  : "overflow-auto",
        )}
    >
        <div
            data-slot="scroll-area-content"
            class={cn(orientation === "vertical" && "w-full min-w-0")}
        >
            {@render children?.()}
        </div>
    </div>
</div>
