<script lang="ts">
import BrandMark from "../brand-mark/BrandMark.svelte";
import ShellNavigation from "./ShellNavigation.svelte";
import type { SiteFooterProps } from "./shell-types.js";

let {
    name,
    homeHref,
    logoSrc,
    description,
    groups,
    copyright,
    note,
}: SiteFooterProps = $props();
</script>

<footer
    data-slot="site-footer"
    class="border-border bg-card text-card-foreground border-t"
>
    <div
        class="mx-auto flex w-full max-w-6xl min-w-0 flex-col gap-12 px-5 py-12 sm:px-8 md:py-16"
    >
        <div
            class="grid min-w-0 grid-cols-1 gap-x-8 gap-y-10 sm:grid-cols-2 lg:grid-cols-[minmax(0,2fr)_repeat(3,minmax(0,1fr))]"
        >
            <div
                class="flex min-w-0 flex-col items-start gap-5 sm:col-span-2 lg:col-span-1"
            >
                <a
                    href={homeHref}
                    aria-label={`${name} home`}
                    class="text-foreground focus-visible:outline-ring inline-flex min-h-11 max-w-full items-center rounded-lg hover:opacity-80 focus-visible:outline-2 focus-visible:outline-offset-4"
                >
                    <BrandMark {name} {logoSrc} />
                </a>
                {#if description}
                    <p
                        class="text-muted-foreground max-w-sm text-sm leading-relaxed"
                    >
                        {description}
                    </p>
                {/if}
            </div>
            {#each groups as group}
                <div class="flex min-w-0 flex-col gap-4">
                    <h2
                        class="recursive-mono text-muted-foreground text-xs font-medium tracking-widest uppercase"
                    >
                        {group.label}
                    </h2>
                    <ShellNavigation
                        links={group.links}
                        label={group.label}
                        vertical
                    />
                </div>
            {/each}
        </div>
        {#if copyright || note}
            <div
                class="border-border text-muted-foreground flex min-w-0 flex-col justify-between gap-3 border-t pt-6 text-xs sm:flex-row"
            >
                {#if copyright}
                    <p>{copyright}</p>
                {/if}
                {#if note}
                    <p class="recursive-mono max-w-xl text-xs">{note}</p>
                {/if}
            </div>
        {/if}
    </div>
</footer>
