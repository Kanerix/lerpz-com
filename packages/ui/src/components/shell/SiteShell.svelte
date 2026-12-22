<script lang="ts">
import { cn } from "../../lib/utils.js";
import SkipLink from "./SkipLink.svelte";
import type { SiteShellProps } from "./shell-types.js";

let {
    header,
    footer,
    notice,
    children,
    mainId = "main-content",
    class: className,
}: SiteShellProps = $props();
</script>

<SkipLink targetId={mainId} />
<div
    data-slot="site-shell"
    class={cn(
        "relative flex min-h-svh min-w-0 flex-col bg-background text-foreground",
        className,
    )}
>
    {@render header()}
    {@render notice?.()}
    <main
        id={mainId}
        tabindex="-1"
        data-slot="site-shell-main"
        class="mx-auto w-full min-w-0 max-w-6xl flex-1 scroll-mt-24 px-5 sm:px-8"
    >
        {@render children()}
    </main>
    {@render footer?.()}
</div>
