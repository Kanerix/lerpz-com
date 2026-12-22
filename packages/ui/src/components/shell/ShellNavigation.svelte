<script lang="ts">
import { cn } from "../../lib/utils.js";
import ShellNavLink from "./ShellNavLink.svelte";
import type { ShellNavigationProps } from "./shell-types.js";
import { shellNavigationVariants } from "./shell-variants.js";

let {
    links,
    currentPath,
    label = "Main navigation",
    vertical = false,
}: ShellNavigationProps = $props();
</script>

<nav
    data-slot="shell-navigation"
    aria-label={label}
    class={cn(shellNavigationVariants({ vertical }))}
>
    {#each links as item}
        <ShellNavLink {item} {currentPath} />
    {/each}
</nav>
