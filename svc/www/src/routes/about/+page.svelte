<script lang="ts">
import Icon from "@iconify/svelte";
import { Button, CompanyArtwork } from "@lerpz/ui";
import { resolve } from "$app/paths";
import ExternalLinkButton from "$lib/components/ExternalLinkButton.svelte";
import { site } from "$lib/config.js";

const principles = [
    {
        title: "Own the whole stack",
        description:
            "I wrote the interface, the API, the agents and the infrastructure. If something breaks, I can open it up and look.",
    },
    {
        title: "Small services, clear jobs",
        description:
            "Each service does one job. It means I can change one thing without holding my breath.",
    },
    {
        title: "Ship it, then sharpen it",
        description:
            "I'd rather put something usable in front of people early than plan it to death. It gets better once I see how it's actually used.",
    },
];
</script>

<svelte:head>
    <title>About | Lerpz</title>
    <meta
        name="description"
        content="Meet the developer behind Lerpz and learn why Lerpz AI exists and how it's built."
    >
</svelte:head>

<section class="page-intro enter flex flex-col">
    <h1 class="page-title max-w-2xl">About Lerpz</h1>
    <p class="text-muted-foreground max-w-2xl text-xl leading-relaxed">
        I build independent software at Lerpz. I got tired of paying for five
        different AI tools, so I started Lerpz AI to bring them together.
    </p>
    <p class="text-muted-foreground max-w-2xl leading-relaxed">
        Most places end up with AI scattered all over. A chat tool here, an
        image generator there, separate logins and separate bills, and nobody
        quite sure who's allowed to use what. Lerpz AI is my attempt at
        replacing that with one thing that actually gets maintained.
    </p>
</section>

<figure
    class="reveal border-border bg-card relative isolate flex min-h-80 min-w-0 flex-col justify-end overflow-hidden rounded-2xl border p-6 wrap-anywhere sm:min-h-112 sm:p-10"
>
    <CompanyArtwork scene="structure" class="absolute inset-0 h-full w-full" />
    <figcaption class="relative flex flex-col gap-3">
        <span class="section-heading max-w-xl"
            >Bring it all into the picture.</span
        >
        <span class="recursive-mono text-muted-foreground text-xs"
            >Lerpz / An independent project</span
        >
    </figcaption>
</figure>

<section
    class="page-section reveal grid min-w-0 grid-cols-1 gap-8 md:grid-cols-[minmax(0,1fr)_minmax(0,2fr)] md:gap-12"
>
    <h2 class="section-heading">How I work</h2>

    <ul class="flex min-w-0 flex-col">
        {#each principles as principle (principle.title)}
            <li class="border-border flex min-w-0 flex-col gap-2 border-t py-8">
                <h3 class="text-xl font-semibold tracking-tight">
                    {principle.title}
                </h3>
                <p class="text-muted-foreground max-w-2xl leading-relaxed">
                    {principle.description}
                </p>
            </li>
        {/each}
    </ul>
</section>

<section class="page-section reveal border-border flex flex-col gap-6 border-t">
    <h2 class="section-heading max-w-2xl">Get to know the builder, too.</h2>
    <p class="text-muted-foreground max-w-2xl leading-relaxed">
        My CV has the official version: jobs, education, where I've worked. The
        code is public too, if you'd rather just read that. Or you can ask me
        something.
    </p>
    <div class="flex flex-wrap items-center gap-3">
        <ExternalLinkButton variant="outline" href={site.portfolioUrl}>
            View my CV
        </ExternalLinkButton>
        <Button href={resolve("/contact")}>
            Contact me
            <Icon icon="fa6-solid:arrow-right" class="size-3.5" />
        </Button>
    </div>
</section>
