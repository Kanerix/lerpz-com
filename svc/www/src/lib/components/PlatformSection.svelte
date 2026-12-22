<script lang="ts">
import Icon from "@iconify/svelte";
import { Button, Disclosure } from "@lerpz/ui";
import { site } from "$lib/config.js";

const services = [
    { name: "app", role: "The product interface.", stack: "SvelteKit" },
    {
        name: "api",
        role: "The core services behind the app.",
        stack: "Rust · Axum",
    },
    {
        name: "artoo",
        role: "Runs the agents and lets them act.",
        stack: "Rust",
    },
    {
        name: "forge",
        role: "Gives each agent its memory and compute.",
        stack: "Rust · Kubernetes",
    },
    {
        name: "www",
        role: "This site, served as static files.",
        stack: "SvelteKit",
    },
];
</script>

<section
    class="page-section reveal grid min-w-0 grid-cols-1 gap-8 border-t border-border md:grid-cols-[minmax(0,1fr)_minmax(0,2fr)] md:gap-12"
>
    <div class="flex min-w-0 flex-col gap-6">
        <p class="section-label">02 / Under the surface</p>
        <div
            class="architecture-mark recursive-mono flex min-w-0 w-fit max-w-full flex-wrap items-center gap-3 rounded-xl border border-border bg-card px-5 py-4 text-xs text-muted-foreground"
            aria-hidden="true"
        >
            <span>app</span><span class="h-px w-6 bg-border"></span
            ><span>api</span><span class="h-px w-6 bg-border"></span
            ><span>agents</span>
        </div>
    </div>
    <div class="flex min-w-0 flex-col gap-8">
        <div class="flex max-w-2xl flex-col gap-5">
            <h2 class="section-heading">
                Built in the open. Yours to look inside.
            </h2>
            <p class="max-w-xl text-lg leading-relaxed text-muted-foreground">
                The code is public. If you want to understand how your workspace
                fits together, you can look for yourself.
            </p>
        </div>
        <Disclosure label="Explore the five services behind Lerpz AI">
            <ul class="flex flex-col">
                {#each services as service (service.name)}
                    <li
                        class="grid min-w-0 grid-cols-1 gap-2 border-t border-border py-4 sm:grid-cols-[4rem_minmax(0,1fr)] sm:gap-x-4"
                    >
                        <span class="recursive-mono text-sm"
                            >{service.name}</span
                        >
                        <div class="flex min-w-0 flex-col gap-1 wrap-anywhere">
                            <span class="text-sm text-muted-foreground"
                                >{service.role}</span
                            >
                            <span
                                class="recursive-mono text-xs text-muted-foreground"
                                >{service.stack}</span
                            >
                        </div>
                    </li>
                {/each}
            </ul>
        </Disclosure>
        <Button
            variant="outline"
            class="w-fit"
            href={site.githubUrl}
            target="_blank"
            rel="noopener noreferrer"
        >
            Read the code
            <Icon icon="fa6-brands:github" class="size-4" />
        </Button>
    </div>
</section>
