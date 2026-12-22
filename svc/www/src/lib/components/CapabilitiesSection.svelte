<script lang="ts">
import Icon from "@iconify/svelte";
import { CompanyArtwork } from "@lerpz/ui";
import { cn } from "@lerpz/ui/lib/utils";

const modes = [
    {
        id: "conversation",
        label: "Think it through",
        icon: "fa6-regular:comment",

        title: "Every idea starts somewhere.",
        description:
            "Talk it through with streaming chat. Search your history when you want to revisit a useful answer.",
        prompt: "Help me find the story in a rough idea.",
        response: "Start with a question. What do you want someone to feel?",
        detail: "A conversation gives the idea a direction.",
        artwork: "A direction takes shape",
    },
    {
        id: "image",
        label: "Make it visual",
        icon: "fa6-regular:image",

        title: "Find a different way to see it.",
        description:
            "Create images and short videos from a prompt. Keep the results in your gallery, ready to find again.",
        prompt: "An imagined landscape. Soft light, unexpected colour.",
        response: "Explore a visual direction.",
        detail: "Images and video give the idea another form.",
        artwork: "A world of possibilities",
    },
    {
        id: "agent",
        label: "Keep it moving",
        icon: "fa6-solid:robot",

        title: "A next step, not a fresh start.",
        description:
            "Agents keep their memory between runs. Continue the work without explaining everything from the beginning.",
        prompt: "Pick up the launch plan where we left off.",
        response: "The idea. The direction. The next step.",
        detail: "Memory gives the work some continuity.",
        artwork: "The next thing connects",
    },
] as const;

let selected = $state<(typeof modes)[number]["id"]>("conversation");
const mode = $derived(modes.find((item) => item.id === selected) ?? modes[0]);
</script>

<section
    id="platform"
    class="page-section flex scroll-mt-24 flex-col gap-8 border-t border-border md:gap-10"
>
    <div
        class="reveal grid min-w-0 grid-cols-1 gap-6 md:grid-cols-[minmax(0,1fr)_minmax(0,2fr)] md:gap-12"
    >
        <p class="section-label">01 / The possibilities</p>
        <div class="flex min-w-0 max-w-2xl flex-col gap-5">
            <h2 class="section-heading">
                A thought. A picture. Something to build on.
            </h2>
            <p class="max-w-xl text-lg leading-relaxed text-muted-foreground">
                Lerpz AI offers different ways to work with AI, with one place
                to bring them together.
            </p>
        </div>
    </div>

    <div
        class="reveal min-w-0 overflow-hidden rounded-2xl border border-border bg-card"
    >
        <div
            class="flex min-w-0 flex-col flex-wrap justify-between gap-5 border-b border-border px-5 py-5 sm:px-8 lg:flex-row lg:items-center"
        >
            <div class="flex flex-col gap-1">
                <span class="text-sm font-medium">Follow an idea</span>
                <span class="recursive-mono text-xs text-muted-foreground"
                    >Interactive concept / sample content</span
                >
            </div>
            <div
                class="flex min-w-0 max-w-full flex-wrap gap-1"
                role="group"
                aria-label="Choose a workspace example"
            >
                {#each modes as item (item.id)}
                    <button
                        type="button"
                        aria-pressed={selected === item.id}
                        aria-controls="workspace-example"
                        onclick={() => (selected = item.id)}
                        class={cn(
                            "surface-interactive inline-flex min-h-11 min-w-0 max-w-full items-center gap-2 rounded-lg px-3 py-2.5 text-sm font-medium transition-colors focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ring",
                            selected === item.id
                                ? "bg-foreground text-background"
                                : "text-muted-foreground hover:bg-muted hover:text-foreground",
                        )}
                    >
                        <Icon
                            icon={item.icon}
                            class="size-3.5"
                            aria-hidden="true"
                        />{item.label}
                    </button>
                {/each}
            </div>
        </div>
        <div
            id="workspace-example"
            class="grid min-w-0 grid-cols-1 lg:grid-cols-[minmax(0,0.85fr)_minmax(0,1.15fr)]"
        >
            {#key selected}
                <div
                    class="example-copy flex min-w-0 flex-col justify-between gap-10 p-6 sm:p-10 lg:p-12"
                >
                    <div class="flex flex-col gap-4">
                        <span class="section-label">{mode.label}</span>
                        <h3
                            class="max-w-sm text-2xl leading-tight font-medium tracking-tight sm:text-3xl"
                        >
                            {mode.title}
                        </h3>
                        <p
                            class="max-w-md text-sm leading-relaxed text-muted-foreground"
                        >
                            {mode.description}
                        </p>
                    </div>
                    <div
                        class="flex flex-col gap-5 border-t border-border pt-6"
                    >
                        <div class="flex flex-col gap-2">
                            <span
                                class="recursive-mono text-xs tracking-wider text-muted-foreground uppercase"
                                >Example prompt</span
                            >
                            <p class="max-w-sm text-sm">{mode.prompt}</p>
                        </div>
                        <div
                            class="flex flex-col gap-2 border-l-2 border-foreground/20 pl-4"
                        >
                            <p
                                class="text-lg leading-snug font-medium tracking-tight"
                            >
                                {mode.response}
                            </p>
                            <p
                                class="text-sm leading-relaxed text-muted-foreground"
                            >
                                {mode.detail}
                            </p>
                        </div>
                    </div>
                </div>
                <figure
                    class="example-art relative isolate flex min-h-80 min-w-0 flex-col wrap-anywhere justify-between overflow-hidden border-t border-border bg-muted/30 p-6 sm:min-h-96 sm:p-8 lg:border-t-0 lg:border-l"
                >
                    <CompanyArtwork
                        scene={mode.id}
                        class="absolute inset-0 h-full w-full"
                    />
                    <span class="section-label relative"
                        >Visual study /
                        {String(modes.indexOf(mode) + 1).padStart(2, "0")}</span
                    >
                    <figcaption
                        class="relative max-w-xs text-2xl leading-tight font-medium tracking-tight sm:text-3xl"
                    >
                        {mode.artwork}
                    </figcaption>
                </figure>
            {/key}
        </div>
        <p
            class="border-t border-border px-5 py-4 text-xs leading-relaxed text-muted-foreground sm:px-8"
        >
            This is an illustrated example, not a live product view. The artwork
            and sample text are not generated outputs.
        </p>
    </div>

    <div
        class="reveal grid min-w-0 grid-cols-1 gap-6 border-y border-border py-8 md:grid-cols-[minmax(0,1fr)_minmax(0,2fr)] md:gap-12"
    >
        <div class="flex min-w-0 items-center gap-3">
            <Icon
                icon="fa6-solid:sliders"
                class="size-4 text-muted-foreground"
                aria-hidden="true"
            />
            <h3 class="text-base font-medium tracking-tight">
                One set of rules.
            </h3>
        </div>
        <p class="max-w-2xl leading-relaxed text-muted-foreground">
            Decide who can use which models in one place. Give your organisation
            a shared workspace, without separate rules for every tool.
        </p>
    </div>
</section>

<style>
.example-copy,
.example-art {
    animation: example-enter 350ms ease-out both;
}

@keyframes example-enter {
    from {
        opacity: 0;
        transform: translateY(8px);
    }
    to {
        opacity: 1;
        transform: translateY(0);
    }
}

@media (prefers-reduced-motion: reduce) {
    .example-copy,
    .example-art {
        animation: none;
    }
}
</style>
