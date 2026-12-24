<script lang="ts">
import Icon from "@iconify/svelte";
import { Button, Tooltip, TooltipContent, TooltipTrigger } from "@lerpz/ui";
import { cn } from "@lerpz/ui/lib/utils";

let {
    loading = false,
    disabled = false,
    onclick,
    class: className,
}: {
    loading?: boolean;
    disabled?: boolean;
    onclick?: () => void;
    class?: string;
} = $props();
</script>

<Tooltip>
    <TooltipTrigger>
        <Button
            variant="ghost"
            size="icon"
            class={cn(className)}
            aria-label={loading ? "Enhancing prompt" : "Enhance prompt"}
            aria-busy={loading}
            disabled={disabled || loading}
            {onclick}
        >
            {#if loading}
                <Icon icon="fa6-solid:spinner" class="animate-spin" />
            {:else}
                <Icon icon="fa6-solid:wand-magic-sparkles" />
            {/if}
        </Button>
    </TooltipTrigger>
    <TooltipContent><p>Refine your prompt</p></TooltipContent>
</Tooltip>
