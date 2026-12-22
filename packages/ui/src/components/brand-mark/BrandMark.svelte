<script lang="ts">
import { cn } from "../../lib/utils.js";

let {
    name,
    description,
    logoSrc = "/lerpz.svg",
    class: className,
}: {
    name: string;
    description?: string;
    logoSrc?: string;
    class?: string;
} = $props();
</script>

<span class={cn("inline-flex min-w-0 items-center gap-3", className)}>
    <img
        src={logoSrc}
        alt=""
        width="32"
        height="32"
        class="size-8 shrink-0 object-contain"
    >
    <span data-slot="brand-name" class="flex min-w-0 flex-col gap-0.5">
        <span
            class="text-lg font-semibold leading-snug tracking-tight wrap-anywhere"
            >{name}</span
        >
        {#if description}
            <span class="text-sm leading-snug text-muted-foreground"
                >{description}</span
            >
        {/if}
    </span>
</span>
