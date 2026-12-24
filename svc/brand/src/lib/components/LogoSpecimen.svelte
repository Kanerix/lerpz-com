<script lang="ts">
import { Button } from "@lerpz/ui";
import { cn } from "@lerpz/ui/lib/utils";
import { asset } from "$app/paths";

let background = $state("card");
let showClearSpace = $state(true);
const backgrounds = [
    { token: "card", label: "Surface" },
    { token: "muted", label: "Muted" },
    { token: "foreground", label: "Contrast" },
];
</script>

<figure
    aria-labelledby="logo-caption"
    class="border-border bg-card min-w-0 rounded-2xl border"
>
    <div
        class="border-border flex max-w-full min-w-0 flex-wrap items-center justify-between gap-4 border-b p-4 sm:px-6"
    >
        <div
            role="group"
            aria-label="Logo specimen background"
            class="flex max-w-full min-w-0 flex-wrap gap-1"
        >
            {#each backgrounds as option}
                <Button
                    variant={background === option.token
                        ? "secondary"
                        : "ghost"}
                    size="sm"
                    class="h-auto min-h-11 max-w-full min-w-0 flex-wrap wrap-anywhere whitespace-normal"
                    aria-pressed={background === option.token}
                    onclick={() => {
                        background = option.token;
                    }}
                >
                    <span
                        class="border-border size-3 rounded-full border"
                        style:background-color={`var(--${option.token})`}
                        aria-hidden="true"
                    ></span>
                    {option.label}
                </Button>
            {/each}
        </div>
        <Button
            variant="ghost"
            size="sm"
            class="h-auto min-h-11 max-w-full min-w-0 flex-wrap wrap-anywhere whitespace-normal"
            aria-pressed={showClearSpace}
            onclick={() => {
                showClearSpace = !showClearSpace;
            }}
            >Clear space {showClearSpace ? "on" : "off"}</Button
        >
    </div>
    <div
        class="logo-stage flex min-h-64 items-center justify-center px-4 py-8 sm:min-h-80 sm:px-8"
        style:background-color={`var(--${background})`}
    >
        <div
            class={cn(
                "clear-space relative flex max-w-full items-center justify-center p-8 sm:p-12",
                showClearSpace && "guides-visible",
            )}
        >
            <img
                src={asset("/lerpz.svg")}
                alt="Original Lerpz logo, unmodified"
                class="size-32 max-w-full min-w-0 object-contain sm:size-40"
                width="160"
                height="160"
                loading="lazy"
            >
        </div>
    </div>
    <figcaption
        id="logo-caption"
        class="border-border text-muted-foreground flex flex-wrap justify-between gap-3 border-t px-6 py-4 text-sm"
    >
        <span class="recursive-mono">Original symbol / SVG</span>
        <span>Guides illustrate breathing room, not part of the logo.</span>
    </figcaption>
</figure>

<style>
.logo-stage {
    transition: background-color 240ms ease;
}
.clear-space::before,
.clear-space::after {
    position: absolute;
    inset: 0;
    pointer-events: none;
    content: "";
    opacity: 0;
    transition: opacity 200ms ease;
}
.clear-space::before {
    border: 1px dashed var(--primary);
}
.clear-space::after {
    inset: 2rem;
    border: 1px solid color-mix(in srgb, var(--primary) 40%, transparent);
}
.guides-visible::before,
.guides-visible::after {
    opacity: 1;
}
@media (min-width: 40rem) {
    .clear-space::after {
        inset: 3rem;
    }
}
@media (prefers-reduced-motion: reduce) {
    .logo-stage,
    .clear-space::before,
    .clear-space::after {
        transition: none;
    }
}
</style>
