<script lang="ts">
import Icon from "@iconify/svelte";
import { Button, ProductArtwork } from "@lerpz/ui";

const values = [
    {
        icon: "fa6-solid:layer-group",
        title: "One shared toolkit",
        description:
            "Every team works from the same centrally maintained AI portal, so tooling stays consistent across the organisation.",
    },
    {
        icon: "fa6-solid:shield-halved",
        title: "Secure by default",
        description:
            "Access is authenticated through your organisation's identity provider, and we only process the data we genuinely need.",
    },
    {
        icon: "fa6-solid:gauge-high",
        title: "Built to move fast",
        description:
            "We ship improvements continuously so the platform keeps pace with how your teams actually work.",
    },
];
</script>

<svelte:head>
    <title>About | Lerpz AI</title>
    <meta
        name="description"
        content="Learn about Lerpz AI, the centrally maintained AI portal for your organisation."
    >
</svelte:head>

<section
    class="enter grid gap-8 py-16 md:grid-cols-[1.3fr_1fr] md:items-center md:py-24"
>
    <div class="flex flex-col gap-5">
        <p class="section-label">About</p>
        <h1 class="display-title max-w-2xl">
            The AI portal for your organisation.
        </h1>
        <p class="text-muted-foreground max-w-2xl text-lg leading-relaxed">
            Lerpz AI brings your organisation's AI tooling together in one
            place. Instead of every team stitching together their own set of
            tools, Lerpz maintains a single, well-supported platform so everyone
            works from the same foundation.
        </p>
    </div>
    <div
        aria-hidden="true"
        class="border-border bg-card relative h-56 overflow-hidden rounded-3xl border md:h-80"
    >
        <ProductArtwork
            scene="model-network"
            class="absolute inset-0 h-full w-full"
        />
    </div>
</section>

<section
    class="reveal border-border flex flex-col gap-8 border-t py-12 md:py-16"
>
    <div class="flex flex-col gap-2">
        <h2 class="text-2xl font-semibold tracking-tight">
            What we care about
        </h2>
        <p class="text-muted-foreground">
            The principles that guide how we build the platform.
        </p>
    </div>

    <div class="grid grid-cols-1 gap-4 md:grid-cols-3">
        {#each values as value (value.title)}
            <div class="border-border flex flex-col gap-4 border-t py-6">
                <div
                    class="bg-muted text-muted-foreground flex size-9 items-center justify-center rounded-lg"
                >
                    <Icon icon={value.icon} class="size-5" />
                </div>
                <h3 class="text-base font-semibold">{value.title}</h3>
                <p class="text-muted-foreground text-sm leading-relaxed">
                    {value.description}
                </p>
            </div>
        {/each}
    </div>
</section>

<section
    class="reveal border-border bg-card mb-16 flex flex-col gap-5 rounded-3xl border p-6 md:p-10"
>
    <h2 class="text-2xl font-semibold tracking-tight">Get in touch</h2>
    <p class="text-muted-foreground max-w-2xl leading-relaxed">
        Want to know more about Lerpz AI or how it fits your organisation? We're
        happy to talk.
    </p>
    <Button href="/contact" class="w-fit"
        >Contact us
        <Icon icon="fa6-solid:arrow-right" class="size-3.5" /></Button
    >
</section>
