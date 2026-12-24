<script lang="ts">
import Icon from "@iconify/svelte";

import { cn } from "../../lib/utils.js";

import ErrorArtwork from "../artwork/ErrorArtwork.svelte";
import { Button } from "../button/index.js";
import { getErrorPageContent } from "./error-page.js";

let {
    status = 404,
    title,
    description,
    siteName = "Lerpz",
    homeHref = "/",
    retryHref,
    homeLabel = "Go home",
    supportHref,
    supportLabel = "Get help",
    class: className,
}: {
    status?: number;
    title?: string;
    description?: string;
    siteName?: string;
    homeHref?: string;
    retryHref?: string;
    homeLabel?: string;
    supportHref?: string;
    supportLabel?: string;
    class?: string;
} = $props();

const content = $derived(getErrorPageContent(status));
</script>

<svelte:head>
    <title>{title ?? content.title} | {siteName}</title>
    <meta name="robots" content="noindex">
</svelte:head>

<section
    class={cn(
        "page-section grid min-w-0 grid-cols-1 items-center gap-8 lg:grid-cols-[minmax(0,1fr)_minmax(0,1fr)] lg:gap-12",
        className,
    )}
>
    <div class="flex min-w-0 flex-col items-start gap-6">
        <div class="flex max-w-xl min-w-0 flex-col gap-4">
            <p class="section-label">Error {status}</p>
            <h1 class="page-title">{title ?? content.title}</h1>
            <p class="text-muted-foreground max-w-lg text-base leading-relaxed">
                {description ?? content.description}
            </p>
        </div>
        <div class="flex max-w-full flex-wrap items-center gap-3">
            {#if content.retryable && retryHref}
                <Button size="lg" href={retryHref} data-sveltekit-reload>
                    Try again
                    <Icon
                        icon="fa6-solid:arrow-rotate-right"
                        class="size-4"
                        aria-hidden="true"
                    />
                </Button>
            {/if}
            <Button
                href={homeHref}
                size="lg"
                variant={content.retryable && retryHref ? "outline" : "default"}
            >
                {homeLabel}
                <Icon
                    icon="fa6-solid:arrow-right"
                    class="size-4"
                    aria-hidden="true"
                />
            </Button>
        </div>
        {#if supportHref}
            <a
                href={supportHref}
                class="text-muted-foreground hover:text-foreground focus-visible:outline-ring inline-flex min-h-11 max-w-full items-center gap-2 rounded-sm text-sm underline underline-offset-4 focus-visible:outline-2 focus-visible:outline-offset-4"
            >
                {supportLabel}
            </a>
        {/if}
    </div>
    <div
        aria-hidden="true"
        class="border-border bg-card relative isolate min-w-0 overflow-hidden rounded-2xl border"
    >
        <ErrorArtwork {status} />
        <span
            class="text-foreground absolute inset-x-0 bottom-4 px-6 text-center text-[clamp(4rem,12vw,8rem)] leading-none font-semibold tracking-tight sm:bottom-6"
            >{status}</span
        >
    </div>
</section>
