<script lang="ts">
import { cn } from "../../lib/utils.js";
import Button from "../button/Button.svelte";
import type { ShellActionProps } from "./shell-types.js";

let {
    children,
    href,
    onclick,
    disabled = false,
    busy = false,
    class: className,
}: ShellActionProps = $props();

function handleClick(event: MouseEvent) {
    if (disabled || busy) {
        event.preventDefault();
        return;
    }
    onclick?.();
}
</script>

{#if href}
    <Button
        data-slot="shell-action"
        {href}
        variant="outline"
        size="lg"
        aria-busy={busy}
        aria-disabled={disabled || busy}
        tabindex={disabled || busy ? -1 : undefined}
        onclick={handleClick}
        class={cn(
            "aria-disabled:pointer-events-none aria-disabled:opacity-50",
            className,
        )}
    >
        {@render children()}
    </Button>
{:else}
    <Button
        data-slot="shell-action"
        type="button"
        variant="outline"
        size="lg"
        disabled={disabled || busy}
        aria-busy={busy}
        onclick={handleClick}
        class={cn(className)}
    >
        {@render children()}
    </Button>
{/if}
