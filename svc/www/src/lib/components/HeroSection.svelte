<script lang="ts">
import Icon from "@iconify/svelte";
import { Button, CompanyArtwork } from "@lerpz/ui";
import { resolve } from "$app/paths";
import { site } from "$lib/config.js";
</script>

<section
    class="page-section grid min-w-0 grid-cols-[minmax(0,1fr)] gap-10 lg:grid-cols-[minmax(0,1.1fr)_minmax(0,1fr)] lg:items-center lg:gap-12"
>
    <div class="enter relative z-10 flex min-w-0 flex-col gap-8">
        <p class="section-label flex items-center gap-3">
            <span class="h-px w-8 bg-foreground/40"></span> Lerpz / Independent
            software
        </p>
        <h1 class="display-title">Less switching. More making.</h1>
        <p
            class="max-w-md text-lg leading-relaxed text-muted-foreground sm:text-xl"
        >
            Think it through. Give it a shape. Pick up where you left off. Lerpz
            AI brings chat, images, video and agents together in one workspace.
        </p>
        <div class="flex flex-wrap items-center gap-3">
            <Button
                size="lg"
                class="h-auto min-h-11 max-w-full whitespace-normal py-2.5"
                href={site.appUrl}
            >
                Open the app
                <Icon icon="fa6-solid:arrow-right" class="size-4" />
            </Button>
            <Button
                variant="ghost"
                size="lg"
                class="h-auto min-h-11 max-w-full whitespace-normal py-2.5"
                href={resolve("/#platform")}
            >
                Take a closer look
                <Icon icon="fa6-solid:arrow-down" class="size-3" />
            </Button>
        </div>
        <div
            class="flex flex-wrap items-center gap-x-5 gap-y-2 border-t border-border pt-5 text-xs text-muted-foreground"
        >
            <span>One login</span><span>Shared models</span
            ><span>Open source</span>
        </div>
    </div>

    <figure
        class="enter hero-art relative isolate flex min-h-80 min-w-0 flex-col justify-between overflow-hidden rounded-2xl border border-border bg-card p-6 sm:min-h-96 sm:p-8"
    >
        <CompanyArtwork
            scene="software-workbench"
            class="absolute inset-0 h-full w-full"
        />
        <div
            class="relative flex min-w-0 flex-wrap items-center justify-between gap-4"
        >
            <span class="section-label">Software workbench</span>
            <span class="recursive-mono text-xs text-muted-foreground"
                >FIG. 01</span
            >
        </div>
        <figcaption
            class="relative flex min-w-0 flex-wrap items-end justify-between gap-6 wrap-anywhere"
        >
            <span
                class="w-full max-w-56 text-2xl leading-tight font-medium tracking-tight sm:text-3xl"
                >Room for the next idea.</span
            >
            <span class="recursive-mono text-xs text-muted-foreground"
                >Lerpz / Software</span
            >
        </figcaption>
    </figure>
</section>

<div
    class="reveal flex flex-wrap items-center justify-between gap-x-8 gap-y-4 border-t border-border py-6"
>
    <p class="section-label">From the first thought to the next step</p>
    <div
        class="flex flex-wrap gap-x-6 gap-y-2 text-sm font-medium tracking-tight sm:gap-x-10"
    >
        <span>Conversations</span><span>Images & video</span
        ><span>Agents with memory</span>
    </div>
</div>

<style>
.hero-art {
    animation-delay: 120ms;
}
</style>
