<script lang="ts">
import Icon from "@iconify/svelte";
import { Button, Tooltip, TooltipContent, TooltipTrigger } from "@lerpz/ui";

let {
    loading = false,
    disabled = false,
    onclick,
}: {
    loading?: boolean;
    disabled?: boolean;
    onclick?: () => void;
} = $props();
</script>

<Tooltip>
    <TooltipTrigger>
        <Button
            variant="ghost"
            size="icon"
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
