<script lang="ts">
import Icon from "@iconify/svelte";
import { Button, ProductArtwork } from "@lerpz/ui";

const contactEmail = "kas@lerpz.com";

const channels = [
    {
        icon: "fa6-solid:envelope",
        title: "Email us",
        description:
            "The fastest way to reach the Lerpz team for questions or support.",
        actionLabel: contactEmail,
        href: `mailto:${contactEmail}`,
    },
    {
        icon: "fa6-brands:github",
        title: "GitHub",
        description:
            "Browse our projects, report issues, or follow along with development.",
        actionLabel: "github.com/lerpz",
        href: "https://github.com/lerpz",
    },
];
</script>

<svelte:head>
    <title>Contact | Lerpz AI</title>
    <meta name="description" content="Get in touch with the Lerpz AI team.">
</svelte:head>

<section
    class="enter grid gap-8 py-16 md:grid-cols-[1.3fr_1fr] md:items-center md:py-24"
>
    <div class="flex flex-col gap-5">
        <p class="section-label">Contact</p>
        <h1 class="display-title max-w-2xl">Let's talk.</h1>
        <p class="text-muted-foreground max-w-2xl text-lg leading-relaxed">
            Have a question, a request, or feedback about Lerpz AI? Reach out
            and we'll get back to you as soon as we can.
        </p>
    </div>
    <div
        aria-hidden="true"
        class="border-border bg-card relative h-56 overflow-hidden rounded-3xl border md:h-80"
    >
        <ProductArtwork
            scene="signal-exchange"
            class="absolute inset-0 h-full w-full"
        />
    </div>
</section>

<section
    class="reveal border-border grid grid-cols-1 gap-8 border-t py-12 md:grid-cols-2 md:py-16"
>
    {#each channels as channel (channel.title)}
        <div class="border-border flex flex-col gap-4 border-t py-6">
            <div
                class="bg-muted text-muted-foreground flex size-9 items-center justify-center rounded-lg"
            >
                <Icon icon={channel.icon} class="size-5" />
            </div>
            <h2 class="text-base font-semibold">{channel.title}</h2>
            <p class="text-muted-foreground text-sm leading-relaxed">
                {channel.description}
            </p>
            <a
                href={channel.href}
                class="text-primary mt-1 inline-flex w-fit items-center gap-2 text-sm font-medium transition-opacity hover:opacity-80"
            >
                {channel.actionLabel}
                <Icon icon="fa6-solid:arrow-right" class="size-3" />
            </a>
        </div>
    {/each}
</section>

<section
    class="reveal border-border bg-card mb-16 flex flex-col gap-5 rounded-3xl border p-6 md:flex-row md:items-center md:justify-between md:p-10"
>
    <div class="flex flex-col gap-1">
        <h2 class="text-xl font-semibold tracking-tight">Prefer email?</h2>
        <p class="text-muted-foreground">
            Drop us a line at
            <a
                href={`mailto:${contactEmail}`}
                class="text-primary underline underline-offset-4 transition-opacity hover:opacity-80"
            >
                {contactEmail}
            </a>
            and we'll take it from there.
        </p>
    </div>
    <Button href={`mailto:${contactEmail}`} class="w-fit"
        ><Icon icon="fa6-solid:envelope" class="size-3.5" />Send an
        email</Button
    >
</section>
