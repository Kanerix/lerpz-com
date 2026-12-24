<script lang="ts">
import { ProductArtwork } from "@lerpz/ui";
import { cn } from "@lerpz/ui/lib/utils";

let {
    title,
    description,

    scene,
    label = "A little room to think",
    class: className,
}: {
    title: string;
    description: string;

    scene: "chat-thinking" | "image-composition" | "video-keyframes";
    label?: string;
    class?: string;
} = $props();
</script>

<div
    class={cn(
        "enter flex w-full min-w-0 flex-col items-center px-4 py-2 text-center",
        className,
    )}
>
    <div
        class="my-auto flex w-full max-w-3xl shrink-0 flex-col items-center gap-4"
    >
        <div
            class="relative isolate flex w-full flex-col items-center gap-2 sm:gap-4"
        >
            <div
                aria-hidden="true"
                class="pointer-events-none relative h-24 w-64 max-w-full overflow-hidden sm:h-28 sm:w-80"
            >
                <ProductArtwork
                    {scene}
                    class="absolute inset-0 h-full w-full"
                />
            </div>
            <p class="section-label">{label}</p>
            <h2
                class="max-w-2xl text-xl font-semibold tracking-tight sm:text-2xl"
            >
                {title}
            </h2>
            <p
                class="text-muted-foreground max-w-lg text-sm leading-relaxed sm:text-base"
            >
                {description}
            </p>
        </div>
    </div>
</div>
