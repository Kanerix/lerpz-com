<script lang="ts">
import Icon from "@iconify/svelte";
import { Artwork, BrandArtwork, Button, Disclosure } from "@lerpz/ui";
import { cn } from "@lerpz/ui/lib/utils";
import { mode } from "mode-watcher";
import { asset, resolve } from "$app/paths";

import LogoSpecimen from "$lib/components/LogoSpecimen.svelte";
import RecursiveSpecimen from "$lib/components/RecursiveSpecimen.svelte";
import type { PageData } from "./$types";

let { data }: { data: PageData } = $props();
let copiedToken = $state("");
let copyStatus = $state("");

const resources = [
    {
        title: "Original logo",
        detail: "SVG / Vector",
        purpose: "The original symbol, sharp at any size.",
        preview: asset("/lerpz.svg"),
        href: asset("/lerpz.svg"),
        filename: "lerpz.svg",
    },
    {
        title: "App icon",
        detail: "PNG / 512 × 512",
        purpose: "For app listings and larger digital placements.",
        preview: asset("/icon-512.png"),
        href: asset("/icon-512.png"),
        filename: "lerpz-icon-512.png",
    },
    {
        title: "Small app icon",
        detail: "PNG / 192 × 192",
        purpose: "For compact digital placements.",
        preview: asset("/icon-192.png"),
        href: asset("/icon-192.png"),
        filename: "lerpz-icon-192.png",
    },
];
const artworks = [
    {
        variant: "orbit",
        title: "Orbit",
        description:
            "Connected forms. A focal point for covers and opening moments.",
    },
    {
        variant: "flow",
        title: "Flow",
        description:
            "Continuous lines. For movement, progress and things coming together.",
    },
    {
        variant: "landscape",
        title: "Landscape",
        description:
            "Layered horizons. A quieter backdrop with room for an idea.",
    },
] as const;
const writingExamples = [
    {
        context: "An action",
        avoid: "Get started on your journey",
        use: "Create a workspace",
        reason: "Name what happens next.",
    },
    {
        context: "An error",
        avoid: "Oops! Something went wrong.",
        use: "We couldn’t save your changes. Try again.",
        reason: "Say what failed and how to continue.",
    },
    {
        context: "An introduction",
        avoid: "Leverage our powerful, seamless solution.",
        use: "Keep your team’s work in one place.",
        reason: "Describe the benefit, not the ambition.",
    },
];
const spacing = [
    {
        label: "Label to detail",
        utility: "gap-2",
        rem: "0.5rem",
        width: "0.5rem",
    },
    {
        label: "Heading to copy",
        utility: "gap-3",
        rem: "0.75rem",
        width: "0.75rem",
    },
    {
        label: "Separate groups",
        utility: "gap-6",
        rem: "1.5rem",
        width: "1.5rem",
    },
    {
        label: "Introduction to content",
        utility: "gap-8",
        rem: "2rem",
        width: "2rem",
    },
    {
        label: "Section padding",
        utility: "page-section",
        rem: "3rem / 5rem",
        width: "5rem",
    },
];

async function copyColour(token: string, value: string) {
    copyStatus = "";
    try {
        await navigator.clipboard.writeText(value);
        copiedToken = token;
        copyStatus = `Copied ${token}: ${value}`;
    } catch {
        copiedToken = "";
        copyStatus =
            "Clipboard access is unavailable. Select and copy the value below the swatch.";
    }
}
</script>

<svelte:head>
    <title>Brand centre | Lerpz</title>
    <meta
        name="description"
        content="The Lerpz identity in practice. Explore our logo, colour palette, variable typography and artwork, and download the assets."
    >
    <link rel="canonical" href="https://brand.lerpz.com/">
    <meta property="og:title" content="Brand centre | Lerpz">
    <meta
        property="og:description"
        content="A shared language for everything we make. Explore the identity and take the assets with you."
    >
    <meta property="og:type" content="website">
    <meta property="og:url" content="https://brand.lerpz.com/">
</svelte:head>

{#snippet sectionIntro(
    number: string,
    label: string,
    title: string,
    description: string,
    headingId: string,
)}
    <div
        class="section-intro reveal grid min-w-0 grid-cols-1 gap-4 md:grid-cols-[minmax(0,1fr)_minmax(0,2fr)] md:gap-12"
    >
        <p class="section-label flex items-start gap-3">
            <span class="text-foreground">{number}</span><span>{label}</span>
        </p>
        <div class="flex min-w-0 max-w-2xl flex-col gap-3">
            <h2 id={headingId} class="section-heading">{title}</h2>
            <p class="max-w-xl leading-relaxed text-muted-foreground">
                {description}
            </p>
        </div>
    </div>
{/snippet}

{#snippet swatch(colour: PageData["colours"][number], featured = false)}
    {@const value = $mode === "dark" ? colour.dark : colour.light}
    <article
        class={cn(
            "flex h-full min-w-0 flex-col gap-3",
            featured && "rounded-2xl border border-border bg-card p-4",
        )}
    >
        <div
            class={cn(
                "relative h-28 overflow-hidden rounded-xl border border-border",
                featured &&
                    "flex min-h-64 flex-1 flex-col justify-between border-0 p-6 sm:min-h-80",
            )}
            style:background-color={`var(--${colour.token})`}
            aria-hidden="true"
        >
            {#if featured}
                <span
                    class="recursive-mono relative z-10 text-xs uppercase tracking-widest text-primary-foreground"
                    >The signature / Electric blue</span
                >
                <span class="palette-orbit" aria-hidden="true"></span>
                <span
                    class="relative z-10 text-8xl font-semibold leading-none tracking-tight text-primary-foreground"
                    >Aa.</span
                >
                <p
                    class="relative z-10 max-w-48 text-sm text-primary-foreground"
                >
                    A little blue goes a long way.
                </p>
            {/if}
        </div>
        <div class="flex min-w-0 flex-wrap items-center justify-between gap-2">
            <h3
                class={featured
                    ? "min-w-0 max-w-full text-xl"
                    : "min-w-0 max-w-full text-base font-semibold"}
            >
                {colour.label}
            </h3>
            <Button
                variant="ghost"
                size="icon-sm"
                class="min-h-11 min-w-11"
                aria-label={`Copy ${colour.label} CSS value`}
                onclick={() => copyColour(colour.token, value)}
            >
                <Icon
                    icon={copiedToken === colour.token
                        ? "fa6-solid:check"
                        : "fa6-regular:copy"}
                />
            </Button>
        </div>
        <code class="select-all break-all text-xs">{value}</code>
        <p class="text-xs text-muted-foreground">
            <code>--{colour.token}</code>
        </p>
        <p class="text-sm leading-relaxed text-muted-foreground">
            {colour.purpose}
        </p>
    </article>
{/snippet}

<section
    class="brand-hero page-intro relative grid min-w-0 grid-cols-1 gap-8 lg:grid-cols-[minmax(0,1.05fr)_minmax(0,1fr)] lg:items-center lg:gap-8"
    aria-labelledby="welcome"
>
    <div
        class="enter relative z-10 flex min-w-0 max-w-full flex-col items-start gap-6"
    >
        <p class="section-label flex items-center gap-3">
            <span
                class="size-2 rounded-full bg-primary"
                aria-hidden="true"
            ></span
            >Lerpz / The brand centre
        </p>
        <h1 id="welcome" class="display-title min-w-0 max-w-full">
            A world of<br>possibility<span class="text-primary">.</span>
        </h1>
        <p class="max-w-md text-lg leading-relaxed text-muted-foreground">
            One identity. Plenty of room to make it your own. Meet the colours,
            forms and words behind Lerpz.
        </p>
        <div class="flex min-w-0 max-w-full flex-wrap gap-3">
            <Button href={resolve("/#resources")} size="lg"
                >Get the assets <Icon icon="fa6-solid:arrow-down" /></Button
            >
            <Button href={resolve("/#logo")} variant="ghost" size="lg"
                >Explore the identity
                <Icon icon="fa6-solid:arrow-right" /></Button
            >
        </div>
        <div
            class="flex min-w-0 max-w-full items-center gap-4 border-t border-border pt-6"
        >
            <img
                src={asset("/lerpz.svg")}
                alt="Lerpz original symbol"
                class="size-10 shrink-0"
                width="40"
                height="40"
            >
            <p class="min-w-0 text-xs leading-relaxed text-muted-foreground">
                The original mark.<br><span class="text-foreground"
                    >The starting point for everything.</span
                >
            </p>
        </div>
    </div>
    <div class="hero-art enter relative min-w-0">
        <figure
            class="overflow-hidden rounded-[2rem] border border-border bg-card"
        >
            <BrandArtwork scene="identity" class="aspect-square w-full" />
            <figcaption
                class="flex flex-wrap items-center justify-between gap-4 border-t border-border px-6 py-4"
            >
                <span class="section-label">01 / Identity study</span>
                <span class="recursive-mono text-xs text-muted-foreground"
                    >Type. Colour. Layout.</span
                >
            </figcaption>
        </figure>
        <span
            class="art-note absolute -left-4 top-8 rounded-full border border-border bg-background/90 px-4 py-2 text-xs backdrop-blur-md sm:-left-6"
            aria-hidden="true"
            >Design in practice.</span
        >
    </div>
</section>

<div
    class="reveal grid min-w-0 grid-cols-1 gap-5 border-y border-border py-6 sm:grid-cols-3 sm:gap-8"
>
    <a
        href={resolve("/#logo")}
        class="index-link flex min-h-11 min-w-0 items-center justify-between gap-4 rounded-sm focus-visible:outline-2 focus-visible:outline-offset-4 focus-visible:outline-ring"
    >
        <span class="flex min-w-0 flex-col gap-1"
            ><span class="section-label">01 / The foundations</span
            ><span class="text-sm font-medium"
                >A mark worth recognising.</span
            ></span
        ><Icon
            icon="fa6-solid:arrow-down"
            class="size-3 text-muted-foreground"
        />
    </a>
    <a
        href={resolve("/#typography")}
        class="index-link flex min-h-11 min-w-0 items-center justify-between gap-4 rounded-sm focus-visible:outline-2 focus-visible:outline-offset-4 focus-visible:outline-ring"
    >
        <span class="flex min-w-0 flex-col gap-1"
            ><span class="section-label">03 / The expression</span
            ><span class="text-sm font-medium"
                >One family. Many voices.</span
            ></span
        ><Icon
            icon="fa6-solid:arrow-down"
            class="size-3 text-muted-foreground"
        />
    </a>
    <a
        href={resolve("/#resources")}
        class="index-link flex min-h-11 min-w-0 items-center justify-between gap-4 rounded-sm focus-visible:outline-2 focus-visible:outline-offset-4 focus-visible:outline-ring"
    >
        <span class="flex min-w-0 flex-col gap-1"
            ><span class="section-label">07 / Your next step</span
            ><span class="text-sm font-medium"
                >Take the identity with you.</span
            ></span
        ><Icon
            icon="fa6-solid:arrow-down"
            class="size-3 text-muted-foreground"
        />
    </a>
</div>

<section
    id="logo"
    class="brand-section page-section flex scroll-mt-40 flex-col gap-8 border-b border-border"
    aria-labelledby="logo-title"
>
    {@render sectionIntro(
        "01",
        "The mark",
        "Distinctive by nature.",
        "Our symbol is the constant. Give it a quiet place to live, preserve the original artwork, and let recognition do the rest.",
        "logo-title",
    )}
    <div
        class="reveal grid min-w-0 grid-cols-1 items-center gap-10 lg:grid-cols-[minmax(0,1.5fr)_minmax(0,1fr)] lg:gap-10"
    >
        <LogoSpecimen />
        <div class="flex flex-col items-start gap-6">
            <h3>Room to be recognised.</h3>
            <p class="leading-relaxed text-muted-foreground">
                Try the symbol on different surfaces. The clear-space guides
                show how a little breathing room keeps the mark distinct.
            </p>
            <ul class="flex w-full flex-col text-sm">
                <li class="flex gap-3 border-t border-border py-4">
                    <Icon
                        icon="fa6-solid:check"
                        class="mt-1 size-3 shrink-0 text-chart-2"
                    />Use the supplied file and original colours.
                </li>
                <li class="flex gap-3 border-t border-border py-4">
                    <Icon
                        icon="fa6-solid:check"
                        class="mt-1 size-3 shrink-0 text-chart-2"
                    />Keep the proportions and leave space around it.
                </li>
                <li class="flex gap-3 border-y border-border py-4">
                    <Icon
                        icon="fa6-solid:xmark"
                        class="mt-1 size-3 shrink-0 text-muted-foreground"
                    />No stretching, recolouring, shadows or overlays.
                </li>
            </ul>
            <Button
                href={asset("/lerpz.svg")}
                download="lerpz.svg"
                variant="outline"
                >Download the original
                <Icon icon="fa6-solid:download" /></Button
            >
        </div>
    </div>
</section>

<section
    id="colours"
    class="brand-section page-section flex scroll-mt-40 flex-col gap-8 border-b border-border"
    aria-labelledby="colours-title"
>
    {@render sectionIntro(
        "02",
        "Colour system",
        "Cool foundations. Electric energy.",
        "Pearl and midnight give the interface its space. Blue brings the focus. Teal and coral add depth to artwork and data, without competing with the next action.",
        "colours-title",
    )}
    <div
        class="reveal flex flex-wrap items-center justify-between gap-4 rounded-xl border border-border bg-card px-5 py-4"
    >
        <p class="text-sm">
            You’re viewing the
            <span class="font-semibold"
                >{$mode === "dark" ? "midnight" : "pearl"}</span
            >
            palette.
        </p>
        <p class="text-xs text-muted-foreground">
            Switch the theme in the header. Copy any value below.
        </p>
    </div>
    <div
        class="reveal grid min-w-0 grid-cols-1 items-start gap-8 lg:grid-cols-[minmax(0,1fr)_minmax(0,2fr)] lg:gap-10"
    >
        <div class="flex h-full flex-col">
            {#each data.colours.filter(
                (colour) => colour.token === "primary",
            ) as colour}
                {@render swatch(colour, true)}
            {/each}
        </div>
        <div
            class="grid min-w-0 grid-cols-1 gap-x-5 gap-y-8 sm:grid-cols-2 xl:grid-cols-3"
        >
            {#each data.colours.filter(
                (colour) => colour.token !== "primary",
            ) as colour}
                {@render swatch(colour)}
            {/each}
        </div>
    </div>
    <div
        class="grid min-w-0 grid-cols-1 gap-4 border-t border-border pt-6 md:grid-cols-[minmax(0,1fr)_minmax(0,2fr)] md:gap-12"
    >
        <p class="section-label">Use the role, not the colour</p>
        <p class="text-sm leading-relaxed text-muted-foreground">
            Use <code>bg-background</code>, <code>text-foreground</code> and the
            other semantic tokens. The values adapt to the theme; your intent
            stays the same. Decorative gradients belong in artwork, not behind
            reading text.
        </p>
    </div>
    <p
        role="status"
        aria-atomic="true"
        class="min-h-6 text-sm text-muted-foreground"
    >
        {copyStatus}
    </p>
</section>

<section
    id="typography"
    class="brand-section page-section flex scroll-mt-40 flex-col gap-8 border-b border-border"
    aria-labelledby="type-title"
>
    {@render sectionIntro(
        "03",
        "Typography",
        "One family. A range of voices.",
        "Recursive moves from precise to expressive without changing its character. Clear sans for the interface, mono for the technical detail, and a little personality when it matters.",
        "type-title",
    )}
    <div class="reveal"><RecursiveSpecimen /></div>
    <div class="reveal grid min-w-0 grid-cols-1 gap-8 md:grid-cols-3">
        <div class="flex flex-col gap-4 border-t border-border pt-6">
            <p class="section-label">Sans / The everyday voice</p>
            <p class="recursive-sans text-3xl tracking-tight">
                Clarity comes first.
            </p>
            <p class="text-sm text-muted-foreground">
                Headings, body copy and controls. Linear forms keep the
                interface easy to read.
            </p>
        </div>
        <div class="flex flex-col gap-4 border-t border-border pt-6">
            <p class="section-label">Mono / The precise voice</p>
            <p class="recursive-mono break-words text-3xl tracking-tight">
                Made to measure.
            </p>
            <p class="text-sm text-muted-foreground">
                Code, values and small labels. A steady rhythm for the details.
            </p>
        </div>
        <div class="flex flex-col gap-4 border-t border-border pt-6">
            <p class="section-label">Casual / The human voice</p>
            <p class="recursive-casual text-3xl tracking-tight">
                A little character.
            </p>
            <p class="text-sm text-muted-foreground">
                Expressive specimens and occasional accents. Use true
                <em>italic</em>, not simulated slant.
            </p>
        </div>
    </div>
    <Disclosure label="Working with Recursive">
        <div class="grid min-w-0 grid-cols-1 gap-6 sm:grid-cols-2">
            <p class="text-sm leading-relaxed text-muted-foreground">
                Use one typeface across the experience. Keep headings short, use
                tight tracking at display sizes, and limit long paragraphs to a
                comfortable reading width. Mono forms are automatic on
                <code>code</code> and <code>pre</code>.
            </p>
            <div class="flex flex-col items-start gap-4">
                <p class="text-sm leading-relaxed text-muted-foreground">
                    The shared utilities set the variable axes:
                    <code>recursive-sans</code>, <code>recursive-mono</code>,
                    <code>recursive-casual</code> and
                    <code>recursive-slant</code>.
                </p>
                <Button
                    href="https://fonts.google.com/specimen/Recursive"
                    variant="outline"
                    size="sm"
                    class="min-h-11 whitespace-normal"
                    target="_blank"
                    rel="noopener noreferrer"
                    >Explore the typeface
                    <Icon icon="fa6-solid:arrow-up-right-from-square" /></Button
                >
            </div>
        </div>
    </Disclosure>
</section>

<section
    id="spacing"
    class="brand-section page-section flex scroll-mt-40 flex-col gap-8 border-b border-border"
    aria-labelledby="spacing-title"
>
    {@render sectionIntro(
        "04",
        "Space & rhythm",
        "Give good ideas room.",
        "Keep related things close. Leave more space between separate ideas. A clear hierarchy does more than another border or a bigger shadow.",
        "spacing-title",
    )}
    <div
        class="reveal grid min-w-0 grid-cols-1 gap-10 lg:grid-cols-2 lg:gap-10"
    >
        <div
            class="specimen-grid flex min-w-0 flex-col justify-center gap-6 rounded-2xl border border-border p-4 sm:p-8"
        >
            <div
                class="flex flex-col gap-3 rounded-xl border border-border bg-card p-4 sm:p-6"
            >
                <p class="section-label">A little space goes a long way</p>
                <h3 class="text-3xl tracking-tight sm:text-4xl">
                    Less noise.<br>More meaning.
                </h3>
                <p
                    class="max-w-sm text-sm leading-relaxed text-muted-foreground"
                >
                    A short heading. One clear thought. Enough room for both to
                    breathe.
                </p>
            </div>
            <p class="text-xs leading-relaxed text-muted-foreground">
                This specimen uses <code>gap-3</code> within the group and
                generous padding around it. Spacing separates ideas; line height
                separates lines.
            </p>
        </div>
        <div class="flex flex-col gap-5">
            <h3>A rhythm you can reuse.</h3>
            <dl class="flex flex-col">
                {#each spacing as item}
                    <div
                        class="grid min-w-0 grid-cols-1 gap-x-4 sm:grid-cols-[minmax(0,1fr)_auto] gap-y-2 border-t border-border py-4"
                    >
                        <dt class="text-sm">{item.label}</dt>
                        <dd
                            class="recursive-mono text-xs text-muted-foreground"
                        >
                            {item.rem}
                        </dd>
                        <dd
                            class="flex flex-wrap items-center gap-3 sm:col-span-2"
                        >
                            <span
                                class="h-2 shrink-0 rounded-full bg-primary/60"
                                style:width={item.width}
                                aria-hidden="true"
                            ></span><code class="text-xs text-muted-foreground"
                                >{item.utility}</code
                            >
                        </dd>
                    </div>
                {/each}
            </dl>
            <p class="text-xs leading-relaxed text-muted-foreground">
                Use rem-based spacing so the layout follows the reader’s text
                size. Keep prose to <code>max-w-xl</code> or
                <code>max-w-2xl</code>.
            </p>
        </div>
    </div>
    <Disclosure label="Type scale and line height reference">
        <div class="grid min-w-0 grid-cols-1 gap-8 md:grid-cols-2">
            <div class="flex flex-col gap-4">
                <p class="text-sm text-muted-foreground">
                    Plain headings inherit these base line heights. Responsive
                    display headings use a tighter rhythm.
                </p>
                <table class="w-full text-left text-sm">
                    <caption class="sr-only">
                        Base typography line heights
                    </caption>
                    <thead>
                        <tr class="border-b border-border">
                            <th scope="col" class="py-3 font-medium">
                                Element
                            </th>
                            <th scope="col" class="py-3 text-right font-medium">
                                Line height
                            </th>
                        </tr>
                    </thead>
                    <tbody>
                        {#each [
                            ["h1", "1.15"],
                            ["h2", "1.25"],
                            ["h3", "1.3"],
                            ["h4", "1.4"],
                            ["h5 / h6", "1.5"],
                            ["Body", "1.65"],
                            ["leading-relaxed", "1.625"],
                        ] as row}
                            <tr class="border-b border-border">
                                <th scope="row" class="py-3 font-normal">
                                    {row[0]}
                                </th>
                                <td class="py-3 text-right">
                                    <code>{row[1]}</code>
                                </td>
                            </tr>
                        {/each}
                    </tbody>
                </table>
            </div>
            <div class="flex flex-col gap-4">
                <h3>Two different kinds of space.</h3>
                <p class="text-sm leading-relaxed text-muted-foreground">
                    Line height controls the space inside a text block. A gap
                    controls the space between blocks. At a 16px text size, a
                    body line height of 1.65 gives a 26.4px line box.
                </p>
                <p class="text-sm leading-relaxed text-muted-foreground">
                    Keep headlines tighter than body copy. Use the shared
                    <code>display-title</code> and
                    <code>section-heading</code> classes for editorial sizes,
                    rather than scaling every heading up.
                </p>
            </div>
        </div>
    </Disclosure>
</section>

<section
    id="writing"
    class="brand-section page-section flex scroll-mt-40 flex-col gap-8 border-b border-border"
    aria-labelledby="writing-title"
>
    {@render sectionIntro(
        "05",
        "The words",
        "Sound like a person.",
        "Direct, considered and easy to understand. We say what something does, tell people what happens next, and leave out the words that do neither.",
        "writing-title",
    )}
    <div class="reveal flex flex-col">
        {#each writingExamples as example}
            <article
                class="grid min-w-0 grid-cols-1 gap-5 border-t border-border py-7 md:grid-cols-[minmax(0,1fr)_minmax(0,2fr)] md:gap-12"
            >
                <div class="flex flex-col gap-2">
                    <h3 class="text-sm font-semibold">{example.context}</h3>
                    <p class="text-sm text-muted-foreground">
                        {example.reason}
                    </p>
                </div>
                <div class="grid min-w-0 grid-cols-1 gap-5 sm:grid-cols-2">
                    <div class="flex flex-col gap-2">
                        <p class="section-label">Instead of</p>
                        <p
                            class="text-sm leading-relaxed text-muted-foreground"
                        >
                            {example.avoid}
                        </p>
                    </div>
                    <div
                        class="flex flex-col gap-2 border-l-2 border-chart-2 pl-5"
                    >
                        <p class="section-label">Say</p>
                        <p class="text-base font-medium leading-relaxed">
                            {example.use}
                        </p>
                    </div>
                </div>
            </article>
        {/each}
    </div>
    <p class="text-sm leading-relaxed text-muted-foreground">
        Write short sentences. Use British spelling. Choose a full stop or a
        comma over a dash. No jargon when an ordinary word will do.
    </p>
</section>

<section
    id="artwork"
    class="brand-section page-section flex scroll-mt-40 flex-col gap-8 border-b border-border"
    aria-labelledby="artwork-title"
>
    {@render sectionIntro(
        "06",
        "Visual language",
        "More than a mark.",
        "Connected orbits, flowing lines and layered horizons. Our artwork gives the identity a wider world, with blue, teal and coral carried through every composition.",
        "artwork-title",
    )}
    <div class="grid min-w-0 grid-cols-1 gap-6 md:grid-cols-3">
        {#each artworks as artwork, index}
            <article
                class="surface-interactive reveal flex min-w-0 flex-col overflow-hidden rounded-2xl border border-border bg-card"
            >
                <div class="overflow-hidden border-b border-border">
                    <Artwork
                        variant={artwork.variant}
                        class="aspect-[4/3] w-full"
                    />
                </div>
                <div class="flex flex-1 flex-col items-start gap-4 p-6">
                    <p class="section-label">Study 0{index + 1} / SVG</p>
                    <h3 class="max-w-full wrap-anywhere">{artwork.title}</h3>
                    <p
                        class="flex-1 text-sm leading-relaxed text-muted-foreground"
                    >
                        {artwork.description}
                    </p>
                    <Button
                        href={asset(`/artwork-${artwork.variant}.svg`)}
                        download={`lerpz-artwork-${artwork.variant}.svg`}
                        variant="outline"
                        size="sm"
                        class="min-h-11 whitespace-normal"
                        aria-label={`Download SVG: ${artwork.title} artwork`}
                        >Download SVG <Icon icon="fa6-solid:download" /></Button
                    >
                </div>
            </article>
        {/each}
    </div>
    <div
        class="grid min-w-0 grid-cols-1 gap-4 md:grid-cols-[minmax(0,1fr)_minmax(0,2fr)] md:gap-12"
    >
        <p class="section-label">Expression, with restraint</p>
        <p class="text-sm leading-relaxed text-muted-foreground">
            Use artwork for covers, hero moments and supporting compositions.
            Keep text on a quiet surface. Never turn decorative forms into a
            replacement logo. Motion should help the composition, and stop when
            the reader prefers reduced motion.
        </p>
    </div>
</section>

<section
    id="resources"
    class="brand-section page-section flex scroll-mt-40 flex-col gap-8"
    aria-labelledby="resources-title"
>
    {@render sectionIntro(
        "07",
        "The toolkit",
        "Ready for your next idea.",
        "Original files. No redrawing required. Download the mark, icons and full reference, or pick an artwork study from the collection above.",
        "resources-title",
    )}
    <div class="reveal grid min-w-0 grid-cols-1 gap-x-10 sm:grid-cols-2">
        {#each resources as resource}
            <article
                class="flex flex-col items-start gap-5 border-t border-border py-7"
            >
                <div class="flex min-w-0 w-full flex-wrap items-center gap-5">
                    <div
                        class="flex size-16 shrink-0 items-center justify-center rounded-xl border border-border bg-card"
                    >
                        {#if resource.preview}
                            <img
                                src={resource.preview}
                                alt=""
                                class="size-10 object-contain"
                                width="40"
                                height="40"
                                loading="lazy"
                            >
                        {:else}
                            <Icon
                                icon="fa6-regular:file-lines"
                                class="size-6 text-muted-foreground"
                            />
                        {/if}
                    </div>
                    <div class="flex min-w-0 max-w-full flex-col gap-1">
                        <h3 class="text-lg">{resource.title}</h3>
                        <p class="recursive-mono text-xs text-muted-foreground">
                            {resource.detail}
                        </p>
                    </div>
                </div>
                <p class="text-sm leading-relaxed text-muted-foreground">
                    {resource.purpose}
                </p>
                <Button
                    href={resource.href}
                    download={resource.filename}
                    variant="outline"
                    size="sm"
                    class="min-h-11 whitespace-normal"
                    aria-label={`Download ${resource.title}`}
                    >Download <Icon icon="fa6-solid:download" /></Button
                >
            </article>
        {/each}
    </div>
    <aside
        class="reveal flex flex-col justify-between gap-5 rounded-2xl border border-border bg-muted/60 p-6 sm:flex-row sm:items-center sm:p-8"
        aria-label="Brand support"
    >
        <div class="flex max-w-md flex-col gap-2">
            <h3 class="text-lg">Making something a little different?</h3>
            <p class="text-sm text-muted-foreground">
                If you’re unsure how to use the identity, ask us before changing
                the artwork.
            </p>
        </div>
        <Button href="mailto:kas@lerpz.com" variant="outline"
            >Ask about the brand
            <Icon icon="fa6-solid:arrow-up-right-from-square" /></Button
        >
    </aside>
</section>

<style>
.brand-hero,
.brand-section {
    min-width: 0;
    overflow-wrap: anywhere;
}
.brand-section :global(.grid > *) {
    min-width: 0;
}
.hero-art {
    padding: 0.75rem;
    isolation: isolate;
}

.palette-orbit {
    position: absolute;
    top: 22%;
    right: -35%;
    width: 110%;
    aspect-ratio: 1;
    border: 1px solid
        color-mix(in srgb, var(--primary-foreground) 35%, transparent);
    border-radius: 50%;
    box-shadow:
        0 0 0 2rem color-mix(in srgb, var(--primary-foreground) 7%, transparent),
        0 0 0 4rem color-mix(in srgb, var(--primary-foreground) 5%, transparent);
    pointer-events: none;
}
.index-link {
    transition: color 200ms ease;
}
.index-link:hover {
    color: var(--primary);
}

@media (prefers-reduced-motion: reduce) {
    .index-link {
        transition: none;
    }
}
</style>
