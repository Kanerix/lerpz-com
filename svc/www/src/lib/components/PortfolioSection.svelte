<script lang="ts">
import Icon from "@iconify/svelte";
import { CompanyArtwork } from "@lerpz/ui";
import ExternalLinkButton from "$lib/components/ExternalLinkButton.svelte";
import { site } from "$lib/config.js";
</script>

<section
    class="page-section reveal border-border grid min-w-0 grid-cols-1 gap-8 border-t lg:grid-cols-2 lg:items-center lg:gap-12"
>
    <figure
        class="border-border bg-card relative isolate flex min-h-80 min-w-0 flex-col justify-end overflow-hidden rounded-2xl border p-6 wrap-anywhere sm:min-h-96 sm:p-8"
    >
        <CompanyArtwork
            scene="workshop"
            class="absolute inset-0 h-full w-full"
        />
        <figcaption class="relative flex flex-col gap-2">
            <span class="section-heading">One builder.</span>
            <span class="recursive-mono text-muted-foreground text-xs"
                >From the first pixel to the infrastructure.</span
            >
        </figcaption>
    </figure>
    <div class="flex min-w-0 flex-col gap-8">
        <div class="flex max-w-xl flex-col gap-5">
            <h2 class="section-heading">
                Small by choice. Hands-on by nature.
            </h2>
            <p class="text-muted-foreground text-lg leading-relaxed">
                I build and run Lerpz, from the interface to the infrastructure.
                When you get in touch, you're talking to the person who made it.
            </p>
            <p class="text-muted-foreground leading-relaxed">
                My CV has the jobs, education and places I've worked. The code
                shows what I'm building.
            </p>
        </div>
        <div class="flex flex-wrap items-center gap-3">
            <ExternalLinkButton variant="outline" href={site.portfolioUrl}>
                View my CV
            </ExternalLinkButton>
            <ExternalLinkButton variant="ghost" href={site.githubUrl}>
                <Icon
                    icon="fa6-brands:github"
                    class="size-4"
                    aria-hidden="true"
                />
                See the code
            </ExternalLinkButton>
        </div>
    </div>
</section>
