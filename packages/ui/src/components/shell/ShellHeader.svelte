<script lang="ts">
import { cn } from "../../lib/utils.js";
import type { ShellHeaderProps } from "./shell-types.js";
import {
    shellHeaderRowVariants,
    shellHeaderVariants,
} from "./shell-variants.js";

let {
    variant = "site",
    leading,
    navigation,
    actions,
    class: className,
}: ShellHeaderProps = $props();
</script>

<header data-slot="shell-header" class={cn(shellHeaderVariants(), className)}>
    <div
        data-slot="shell-header-row"
        class={cn(shellHeaderRowVariants({ variant }))}
    >
        <div
            class="shell-header-leading flex max-w-full min-w-[min(6.5rem,100%)] flex-1 flex-wrap items-center gap-3"
        >
            {@render leading()}
        </div>
        {#if navigation}
            <div
                class="shell-header-navigation hidden max-w-full min-w-0 flex-1 justify-center"
            >
                {@render navigation()}
            </div>
        {/if}
        {#if actions}
            <div
                class="[&_button]:text-foreground flex max-w-full min-w-0 flex-wrap items-center gap-2 [&_[data-slot=button]]:min-h-11 [&_button]:min-h-11 [&_button]:min-w-11 [&_button]:rounded-lg [&_button>svg]:size-5"
            >
                {@render actions()}
            </div>
        {/if}
    </div>
</header>

<style>
[data-slot="shell-header"] {
    container-type: inline-size;
    container-name: shell-header;
}

@container shell-header (min-width: 70rem) {
    .shell-header-leading {
        flex: 0 1 auto;
    }

    .shell-header-navigation {
        display: flex;
    }
}
</style>
