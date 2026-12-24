<script lang="ts">
import Icon from "@iconify/svelte";
import { Button, CompanyArtwork } from "@lerpz/ui";
import { site } from "$lib/config.js";
</script>

<section
    class="page-section grid min-w-0 grid-cols-[minmax(0,1fr)] gap-10 lg:grid-cols-[minmax(0,1.1fr)_minmax(0,1fr)] lg:items-center lg:gap-12"
>
    <div class="enter relative z-10 flex min-w-0 flex-col gap-8">
        <h1 class="display-title">Less switching. More making.</h1>
        <p
            class="text-muted-foreground max-w-md text-lg leading-relaxed sm:text-xl"
        >
            Think it through. Give it a shape. Pick up where you left off. Lerpz
            AI brings chat, images, video and agents together in one workspace.
        </p>
        <div class="flex flex-col gap-4">
            <div class="flex flex-wrap items-center gap-3">
                <Button
                    size="lg"
                    class="h-auto min-h-11 max-w-full py-2.5 whitespace-normal"
                    href={site.requestAccessUrl}
                >
                    Ask for access
                    <Icon icon="fa6-solid:arrow-right" class="size-4" />
                </Button>
                <Button
                    variant="outline"
                    size="lg"
                    class="h-auto min-h-11 max-w-full py-2.5 whitespace-normal"
                    href={site.appUrl}
                >
                    Open the app
                </Button>
            </div>
            <p class="text-muted-foreground max-w-md text-sm leading-relaxed">
                You sign in with Microsoft Entra ID, and I need to add your
                account first.
            </p>
        </div>
        <div
            class="border-border text-muted-foreground flex flex-wrap items-center gap-x-5 gap-y-2 border-t pt-5 text-xs"
        >
            <span>One login</span><span>Shared models</span
            ><span>Open source</span>
        </div>
    </div>

    <figure
        class="enter hero-art border-border bg-card relative isolate flex min-h-96 min-w-0 flex-col justify-end overflow-hidden rounded-2xl border p-6 sm:p-8"
    >
        <CompanyArtwork
            scene="software-workbench"
            class="absolute inset-0 h-full w-full"
        />
        <figcaption
            class="relative max-w-56 text-2xl leading-tight font-medium tracking-tight wrap-anywhere sm:text-3xl"
        >
            Room for the next idea.
        </figcaption>
    </figure>
</section>

<div
    class="reveal border-border grid min-w-0 grid-cols-1 gap-3 border-t py-8 md:grid-cols-[minmax(0,1fr)_minmax(0,2fr)] md:gap-12"
>
    <h2 class="text-base font-medium tracking-tight">
        Decide who can use which models.
    </h2>
    <p class="text-muted-foreground max-w-2xl leading-relaxed">
        One workspace for your organisation, with one set of rules.
    </p>
</div>

<style>
.hero-art {
    animation-delay: 120ms;
}
</style>
