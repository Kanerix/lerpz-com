<script lang="ts">
import Icon from "@iconify/svelte";
import { Button, CompanyArtwork } from "@lerpz/ui";

import { site } from "$lib/config.js";

const mailto = `mailto:${site.contactEmail}`;

const channels = [
    {
        icon: "fa6-solid:envelope",
        title: "Email me",
        description: "Quickest way to get hold of me.",
        actionLabel: site.contactEmail,
        href: mailto,
    },
    {
        icon: "fa6-brands:github",
        title: "GitHub",
        description:
            "The code's all public. Open an issue if something's broken.",
        actionLabel: "Browse the code",
        href: site.githubUrl,
        external: true,
    },
    {
        icon: "fa6-solid:briefcase",
        title: "Portfolio",
        description: "My CV. Jobs, education, and where I've worked.",
        actionLabel: "portfolio.lerpz.com",
        href: site.portfolioUrl,
        external: true,
    },
];
</script>

<svelte:head>
    <title>Contact | Lerpz</title>
    <meta
        name="description"
        content="Questions, feedback or a bug to report? Get in touch with the developer behind Lerpz."
    >
</svelte:head>

<section
    class="page-intro grid min-w-0 grid-cols-1 lg:grid-cols-[minmax(0,1.15fr)_minmax(0,1fr)] lg:items-center lg:gap-12"
>
    <div class="enter flex min-w-0 flex-col gap-5">
        <h1 class="page-title">Contact Lerpz</h1>
        <p class="text-muted-foreground max-w-lg text-lg leading-relaxed">
            Got a question about Lerpz or Lerpz AI, or want to tell me
            something's broken? Send it over and I'll reply when I can.
        </p>
        <Button size="lg" class="w-fit" href={mailto}
            >Send an email
            <Icon icon="fa6-solid:arrow-right" class="size-4" /></Button
        >
    </div>
    <figure
        class="enter border-border bg-card relative isolate flex min-h-80 min-w-0 flex-col justify-end overflow-hidden rounded-2xl border p-6 wrap-anywhere sm:min-h-96 sm:p-8"
    >
        <CompanyArtwork
            scene="contact"
            class="absolute inset-0 h-full w-full"
        />
        <figcaption
            class="relative max-w-xs text-2xl leading-tight font-medium tracking-tight sm:text-3xl"
        >
            Good things start with a conversation.
        </figcaption>
    </figure>
</section>

<section
    aria-label="Contact channels"
    class="reveal grid grid-cols-1 gap-x-10 pb-12 md:grid-cols-3 md:pb-20"
>
    {#each channels as channel (channel.title)}
        <div class="border-border flex min-w-0 flex-col gap-5 border-t py-8">
            <Icon
                icon={channel.icon}
                class="text-muted-foreground size-5"
                aria-hidden="true"
            />
            <h2 class="text-2xl font-semibold tracking-tight">
                {channel.title}
            </h2>
            <p class="text-muted-foreground text-sm leading-relaxed">
                {channel.description}
            </p>
            <a
                href={channel.href}
                target={channel.external ? "_blank" : undefined}
                rel={channel.external ? "noopener noreferrer" : undefined}
                class="text-foreground focus-visible:outline-ring inline-flex min-h-11 w-fit max-w-full min-w-0 items-center gap-2 rounded-sm text-sm font-medium wrap-anywhere underline underline-offset-4 hover:decoration-2 focus-visible:outline-2 focus-visible:outline-offset-4"
            >
                <span class="min-w-0">{channel.actionLabel}</span>
                <Icon
                    icon={channel.external
                        ? "fa6-solid:arrow-up-right-from-square"
                        : "fa6-solid:arrow-right"}
                    class="size-3"
                    aria-hidden="true"
                />
                {#if channel.external}
                    <span class="sr-only">(opens in a new tab)</span>
                {/if}
            </a>
        </div>
    {/each}
</section>
