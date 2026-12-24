<script lang="ts">
import { Button } from "@lerpz/ui";

let weight = $state(600);
let mono = $state(0);
let casual = $state(0);
let slant = $state(0);
let cursive = $state(0);
let text = $state("Make room for possibility.");
const presets = [
    {
        label: "Editorial",
        weight: 600,
        mono: 0,
        casual: 0,
        slant: 0,
        cursive: 0,
    },
    {
        label: "Technical",
        weight: 450,
        mono: 1,
        casual: 0,
        slant: 0,
        cursive: 0,
    },
    {
        label: "Expressive",
        weight: 650,
        mono: 0,
        casual: 1,
        slant: -10,
        cursive: 1,
    },
] as const;

function applyPreset(preset: (typeof presets)[number]) {
    weight = preset.weight;
    mono = preset.mono;
    casual = preset.casual;
    slant = preset.slant;
    cursive = preset.cursive;
}

function resetAxes() {
    applyPreset(presets[0]);
    text = "Make room for possibility.";
}
</script>

<section
    aria-labelledby="specimen-title"
    class="type-lab border-border bg-card min-w-0 rounded-2xl border"
>
    <div
        class="border-border flex max-w-full min-w-0 flex-wrap items-center justify-between gap-4 border-b px-6 py-4 sm:px-8"
    >
        <h3 class="section-label" id="specimen-title">
            Recursive / Type playground
        </h3>
        <Button
            variant="ghost"
            size="sm"
            class="h-auto min-h-11 max-w-full min-w-0 flex-wrap wrap-anywhere whitespace-normal"
            onclick={resetAxes}
            >Reset specimen</Button
        >
    </div>
    <div
        class="grid min-w-0 grid-cols-1 lg:grid-cols-[minmax(0,1.7fr)_minmax(0,1fr)]"
    >
        <div class="flex min-w-0 flex-col justify-between gap-6 p-4 sm:p-8">
            <div
                role="group"
                aria-label="Typeface presets"
                class="flex max-w-full min-w-0 flex-wrap gap-2"
            >
                {#each presets as preset}
                    <Button
                        variant={weight === preset.weight &&
                        mono === preset.mono &&
                        casual === preset.casual &&
                        slant === preset.slant &&
                        cursive === preset.cursive
                            ? "secondary"
                            : "ghost"}
                        size="sm"
                        class="h-auto min-h-11 max-w-full min-w-0 flex-wrap wrap-anywhere whitespace-normal"
                        aria-pressed={weight === preset.weight &&
                            mono === preset.mono &&
                            casual === preset.casual &&
                            slant === preset.slant &&
                            cursive === preset.cursive}
                        onclick={() => applyPreset(preset)}
                        >{preset.label}</Button
                    >
                {/each}
            </div>
            <p
                id="recursive-preview"
                class="specimen-preview min-h-40 text-3xl leading-[1.2] tracking-tight sm:text-4xl lg:text-5xl"
                style:font-weight={weight}
                style:--rec-mono={mono}
                style:--rec-casl={casual}
                style:--rec-slnt={slant}
                style:--rec-crsv={cursive}
            >
                {text || "Make room for possibility."}
            </p>
            <div class="flex flex-col gap-2">
                <label for="specimen-text" class="section-label"
                    >Try your own words</label
                >
                <input
                    id="specimen-text"
                    type="text"
                    maxlength="100"
                    bind:value={text}
                    aria-controls="recursive-preview"
                    class="border-input bg-background text-foreground focus-visible:outline-ring w-full max-w-full min-w-0 rounded-lg border px-4 py-3 text-base focus-visible:outline-2 focus-visible:outline-offset-2"
                >
            </div>
        </div>
        <fieldset
            aria-describedby="specimen-help"
            class="border-border bg-muted/40 flex min-w-0 flex-col gap-4 border-t p-4 sm:p-8 lg:border-t-0 lg:border-l"
        >
            <legend class="sr-only">Adjust the Recursive font axes</legend>
            <p class="section-label">Five axes. One family.</p>
            <div class="flex flex-col gap-3">
                <label
                    for="recursive-weight"
                    class="flex flex-wrap justify-between gap-3 text-sm"
                    ><span
                        >Weight
                        <code class="text-muted-foreground text-xs"
                            >wght</code
                        ></span
                    ><span aria-hidden="true" class="recursive-mono"
                        >{weight}</span
                    ></label
                >
                <input
                    id="recursive-weight"
                    type="range"
                    min="300"
                    max="1000"
                    step="10"
                    bind:value={weight}
                    aria-controls="recursive-preview"
                    class="accent-primary focus-visible:outline-ring min-h-11 w-full cursor-pointer focus-visible:outline-2 focus-visible:outline-offset-4"
                >
            </div>
            <div class="flex flex-col gap-3">
                <label
                    for="recursive-mono"
                    class="flex flex-wrap justify-between gap-3 text-sm"
                    ><span
                        >Monospace
                        <code class="text-muted-foreground text-xs"
                            >MONO</code
                        ></span
                    ><span aria-hidden="true" class="recursive-mono"
                        >{mono.toFixed(2)}</span
                    ></label
                >
                <input
                    id="recursive-mono"
                    type="range"
                    min="0"
                    max="1"
                    step="0.01"
                    bind:value={mono}
                    aria-controls="recursive-preview"
                    class="accent-primary focus-visible:outline-ring min-h-11 w-full cursor-pointer focus-visible:outline-2 focus-visible:outline-offset-4"
                >
            </div>
            <div class="flex flex-col gap-3">
                <label
                    for="recursive-casual"
                    class="flex flex-wrap justify-between gap-3 text-sm"
                    ><span
                        >Casual
                        <code class="text-muted-foreground text-xs"
                            >CASL</code
                        ></span
                    ><span aria-hidden="true" class="recursive-mono"
                        >{casual.toFixed(2)}</span
                    ></label
                >
                <input
                    id="recursive-casual"
                    type="range"
                    min="0"
                    max="1"
                    step="0.01"
                    bind:value={casual}
                    aria-controls="recursive-preview"
                    class="accent-primary focus-visible:outline-ring min-h-11 w-full cursor-pointer focus-visible:outline-2 focus-visible:outline-offset-4"
                >
            </div>
            <div class="flex flex-col gap-3">
                <label
                    for="recursive-slant"
                    class="flex flex-wrap justify-between gap-3 text-sm"
                    ><span
                        >Slant
                        <code class="text-muted-foreground text-xs"
                            >slnt</code
                        ></span
                    ><span aria-hidden="true" class="recursive-mono"
                        >{slant}°</span
                    ></label
                >
                <input
                    id="recursive-slant"
                    type="range"
                    min="-15"
                    max="0"
                    step="1"
                    bind:value={slant}
                    aria-controls="recursive-preview"
                    class="accent-primary focus-visible:outline-ring min-h-11 w-full cursor-pointer focus-visible:outline-2 focus-visible:outline-offset-4"
                >
            </div>
            <div class="flex flex-col gap-3">
                <label for="recursive-cursive" class="text-sm"
                    >Cursive
                    <code class="text-muted-foreground text-xs"
                        >CRSV</code
                    ></label
                >
                <select
                    id="recursive-cursive"
                    bind:value={cursive}
                    aria-controls="recursive-preview"
                    class="border-input bg-background text-foreground focus-visible:outline-ring w-full max-w-full min-w-0 rounded-lg border px-3 py-3 text-base focus-visible:outline-2 focus-visible:outline-offset-2"
                >
                    <option value={0}>Roman forms</option>
                    <option value={0.5}>Automatic with slant</option>
                    <option value={1}>Cursive forms</option>
                </select>
            </div>
            <p
                id="specimen-help"
                class="text-muted-foreground text-sm leading-relaxed"
            >
                Choose a preset or adjust each axis. Only this specimen changes;
                the page keeps its own typography.
            </p>
        </fieldset>
    </div>
</section>

<style>
.type-lab {
    overflow-wrap: anywhere;
}
</style>
