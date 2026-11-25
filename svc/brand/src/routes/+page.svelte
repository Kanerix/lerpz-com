<script lang="ts">
import Icon from "@iconify/svelte";
import { Button } from "@lerpz/ui";
import { mode } from "mode-watcher";
import { asset, resolve } from "$app/paths";
import type { PageData } from "./$types";

let { data }: { data: PageData } = $props();
let copiedToken = $state("");
let copyStatus = $state("");

const resources = [
    {
        title: "Lerpz logo",
        detail: "SVG · Scalable artwork",
        href: asset("/lerpz.svg"),
        filename: "lerpz.svg",
    },
    {
        title: "App icon",
        detail: "PNG · 512 × 512 pixels",
        href: asset("/icon-512.png"),
        filename: "lerpz-icon-512.png",
    },
    {
        title: "Small app icon",
        detail: "PNG · 192 × 192 pixels",
        href: asset("/icon-192.png"),
        filename: "lerpz-icon-192.png",
    },
    {
        title: "Brand guide",
        detail: "Markdown · Full design reference",
        href: resolve("/brand-guide.md"),
        filename: "lerpz-brand-guide.md",
    },
];

async function copyColour(token: string, value: string) {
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
  <meta name="description" content="Lerpz brand guidelines, logo downloads, colours and typography. A reference for anyone working with our identity." />
  <link rel="canonical" href="https://brand.lerpz.com/" />
  <meta property="og:title" content="Lerpz brand centre" />
  <meta property="og:description" content="Our identity, in one place. Guidelines and assets for working with the Lerpz brand." />
  <meta property="og:type" content="website" />
  <meta property="og:url" content="https://brand.lerpz.com/" />
</svelte:head>

<section class="grid gap-10 py-16 md:grid-cols-[1.5fr_1fr] md:items-center md:gap-16 md:py-24" aria-labelledby="welcome">
  <div class="flex max-w-2xl flex-col gap-6">
    <p class="text-xs font-medium uppercase tracking-widest text-muted-foreground">The Lerpz identity</p>
    <h1 id="welcome" class="text-4xl tracking-tight sm:text-5xl md:text-6xl">Our brand.<br />In one place.</h1>
    <p class="max-w-xl text-lg leading-relaxed text-muted-foreground">The essentials for working with Lerpz. Find our logo, explore the design language and download the assets you need.</p>
    <div class="flex flex-wrap gap-3">
      <Button href={resolve("/#resources")} size="lg">Get the assets <Icon icon="fa6-solid:arrow-down" /></Button>
      <Button href={resolve("/#logo")} variant="ghost" size="lg">Explore the guidelines <Icon icon="fa6-solid:arrow-right" /></Button>
    </div>
  </div>
  <div class="flex aspect-square items-center justify-center rounded-xl bg-muted p-12" aria-label="Lerpz logo preview">
    <img src={asset("/lerpz.svg")} alt="Lerpz symbol" class="w-full max-w-48" width="192" height="192" />
  </div>
</section>

<div class="grid gap-6 border-y border-border/60 py-8 sm:grid-cols-3">
  <a href={resolve("/#logo")} class="group flex flex-col gap-2 rounded-lg focus-visible:outline-2 focus-visible:outline-offset-4 focus-visible:outline-ring">
    <span class="flex items-center justify-between gap-4 font-semibold">The essentials <Icon icon="fa6-solid:arrow-right" class="size-3 text-muted-foreground" /></span>
    <span class="text-sm text-muted-foreground">Start with our logo and how to use it.</span>
  </a>
  <a href={resolve("/#colours")} class="group flex flex-col gap-2 rounded-lg focus-visible:outline-2 focus-visible:outline-offset-4 focus-visible:outline-ring">
    <span class="flex items-center justify-between gap-4 font-semibold">Design with Lerpz <Icon icon="fa6-solid:arrow-right" class="size-3 text-muted-foreground" /></span>
    <span class="text-sm text-muted-foreground">Colours, type and a quieter visual language.</span>
  </a>
  <a href={resolve("/#resources")} class="group flex flex-col gap-2 rounded-lg focus-visible:outline-2 focus-visible:outline-offset-4 focus-visible:outline-ring">
    <span class="flex items-center justify-between gap-4 font-semibold">Ready to use <Icon icon="fa6-solid:arrow-right" class="size-3 text-muted-foreground" /></span>
    <span class="text-sm text-muted-foreground">Download the original files and brand guide.</span>
  </a>
</div>

<section id="logo" class="flex scroll-mt-32 flex-col gap-8 border-b border-border/60 py-16 md:py-24" aria-labelledby="logo-title">
  <div class="flex max-w-2xl flex-col gap-3">
    <p class="text-xs font-medium uppercase tracking-widest text-muted-foreground">01 / Logo</p>
    <h2 id="logo-title">A recognisable starting point.</h2>
    <p class="leading-relaxed text-muted-foreground">Use the original Lerpz symbol supplied here. The SVG stays sharp at any size, from a navigation bar to a presentation.</p>
  </div>
  <div class="grid items-center gap-8 md:grid-cols-2 md:gap-16">
    <div class="flex min-h-64 items-center justify-center rounded-xl bg-muted p-10">
      <img src={asset("/lerpz.svg")} alt="Original Lerpz logo" class="size-40" width="160" height="160" loading="lazy" />
    </div>
    <div class="flex flex-col items-start gap-6">
      <h3>Keep the artwork intact.</h3>
      <ul class="flex list-disc flex-col gap-3 pl-5 text-muted-foreground">
        <li>Use the supplied file rather than redrawing the symbol.</li>
        <li>Keep its proportions and original colours.</li>
        <li>Give it room to breathe and a quiet background.</li>
        <li>Avoid effects, stretching or placing text over the symbol.</li>
      </ul>
      <Button href={asset("/lerpz.svg")} download="lerpz.svg" variant="outline">Download the SVG <Icon icon="fa6-solid:download" /></Button>
    </div>
  </div>
</section>

<section id="colours" class="flex scroll-mt-32 flex-col gap-8 border-b border-border/60 py-16 md:py-24" aria-labelledby="colours-title">
  <div class="flex max-w-2xl flex-col gap-3">
    <p class="text-xs font-medium uppercase tracking-widest text-muted-foreground">02 / Colours</p>
    <h2 id="colours-title">Warm neutrals. One blue accent.</h2>
    <p class="leading-relaxed text-muted-foreground">Blue marks what matters. The rest of the interface uses warm, quiet neutrals. Separate content with space and hairlines rather than heavy boxes.</p>
    <p class="text-sm text-muted-foreground">These values come from the shared UI stylesheet. Toggle the theme to see the {$mode === "dark" ? "light" : "dark"} palette. Each copy button copies the displayed CSS value.</p>
  </div>
  <div class="grid gap-x-6 gap-y-8 sm:grid-cols-2 md:grid-cols-3">
    {#each data.colours as colour}
      {@const value = $mode === "dark" ? colour.dark : colour.light}
      <div class="flex flex-col gap-3">
        <div class="h-28 rounded-lg border border-border" style:background-color={`var(--${colour.token})`} aria-label={`${colour.label} colour swatch`}></div>
        <div class="flex items-center justify-between gap-2">
          <span class="font-semibold">{colour.label}</span>
          <Button variant="ghost" size="icon-sm" aria-label={`Copy ${colour.label} CSS value`} onclick={() => copyColour(colour.token, value)}>
            <Icon icon={copiedToken === colour.token ? "fa6-solid:check" : "fa6-regular:copy"} />
          </Button>
        </div>
        <code class="break-all text-xs">{value}</code>
        <p class="text-xs text-muted-foreground"><code>--{colour.token}</code></p>
        <p class="text-sm text-muted-foreground">{colour.purpose}</p>
      </div>
    {/each}
  </div>
  <p role="status" aria-live="polite" class="text-sm text-muted-foreground">{copyStatus}</p>
</section>

<section id="typography" class="flex scroll-mt-32 flex-col gap-8 border-b border-border/60 py-16 md:py-24" aria-labelledby="type-title">
  <div class="flex max-w-2xl flex-col gap-3">
    <p class="text-xs font-medium uppercase tracking-widest text-muted-foreground">03 / Typography</p>
    <h2 id="type-title">One typeface. Room to express.</h2>
    <p class="leading-relaxed text-muted-foreground">Recursive is our typeface for headings, body copy and code. Its variable axes let the same family move between sans, mono, linear and casual forms.</p>
  </div>
  <div class="grid gap-8 md:grid-cols-[1.5fr_1fr] md:gap-16">
    <div class="flex min-w-0 flex-col gap-6 rounded-xl bg-muted p-6 sm:p-8">
      <p class="text-5xl font-semibold tracking-tight sm:text-7xl">Recursive</p>
      <p class="break-words text-xl tracking-tight sm:text-2xl">ABCDEFGHIJKLMNOPQRSTUVWXYZ<br />abcdefghijklmnopqrstuvwxyz<br />0123456789</p>
      <div class="flex flex-wrap gap-x-6 gap-y-2 border-t border-border pt-4 text-sm">
        <span class="recursive-sans">Sans</span>
        <span class="recursive-mono">Mono</span>
        <span class="recursive-casual">Casual</span>
        <em>Italic</em>
      </div>
    </div>
    <div class="flex flex-col items-start gap-6">
      <h3>Let typography do the work.</h3>
      <ul class="flex list-disc flex-col gap-3 pl-5 text-muted-foreground">
        <li>Use size and weight to create hierarchy.</li>
        <li>Keep headings tightly tracked and body copy comfortably spaced.</li>
        <li>Use monospace forms for code and service names.</li>
        <li>Keep paragraphs short and line lengths manageable.</li>
      </ul>
      <Button href="https://fonts.google.com/specimen/Recursive" variant="outline" target="_blank" rel="noopener noreferrer">Get Recursive <Icon icon="fa6-solid:arrow-up-right-from-square" /></Button>
    </div>
  </div>
</section>

<section id="spacing" class="flex scroll-mt-32 flex-col gap-8 border-b border-border/60 py-16 md:py-24" aria-labelledby="spacing-title">
  <div class="flex max-w-2xl flex-col gap-3">
    <p class="text-xs font-medium uppercase tracking-widest text-muted-foreground">04 / Spacing</p>
    <h2 id="spacing-title">Give ideas room to breathe.</h2>
    <p class="leading-relaxed text-muted-foreground">Keep related text close. Leave more space between separate ideas. Line height controls the space inside a text block; layout gaps control the space around it.</p>
  </div>
  <div class="grid gap-8 md:grid-cols-2 md:gap-16">
    <div class="flex flex-col gap-6">
      <div class="flex flex-col gap-3 rounded-xl bg-muted p-6 sm:p-8">
        <h3>A heading can wrap.<br />Keep its lines close.</h3>
        <p class="max-w-xl text-muted-foreground">Supporting copy sits 12px below this heading. Its more generous line height makes a longer paragraph comfortable to read.</p>
      </div>
      <p class="text-sm text-muted-foreground">This example uses <code>gap-3</code>, an <code>h3</code> line height of 1.3 and the default body line height of 1.65.</p>
      <div class="flex flex-col gap-3">
        <h3>Space between elements</h3>
        <p class="text-sm text-muted-foreground">Headings have no automatic bottom margin. Set spacing on the parent with flex or grid and <code>gap</code>.</p>
        <dl class="flex flex-col">
          <div class="flex flex-wrap items-start justify-between gap-2 border-b border-border/60 py-3"><dt class="text-sm">Heading to supporting copy</dt><dd class="text-sm"><code>gap-3</code> · 12px</dd></div>
          <div class="flex flex-wrap items-start justify-between gap-2 border-b border-border/60 py-3"><dt class="text-sm">Label to supporting detail</dt><dd class="text-sm"><code>gap-2</code> · 8px</dd></div>
          <div class="flex flex-wrap items-start justify-between gap-2 border-b border-border/60 py-3"><dt class="text-sm">Separate text or action groups</dt><dd class="text-sm"><code>gap-6</code> · 24px</dd></div>
          <div class="flex flex-wrap items-start justify-between gap-2 border-b border-border/60 py-3"><dt class="text-sm">Section introduction to content</dt><dd class="text-sm"><code>gap-8</code> · 32px</dd></div>
          <div class="flex flex-wrap items-start justify-between gap-2 py-3"><dt class="text-sm">Section padding, top and bottom</dt><dd class="text-sm">64px · 96px from <code>md</code></dd></div>
        </dl>
        <p class="text-xs text-muted-foreground">Starting points, not fixed rules. Pixel values assume a 16px root font size; use the rem-based utilities so spacing scales with it.</p>
      </div>
    </div>
    <div class="flex flex-col gap-6">
      <div class="flex flex-col gap-3">
        <h3>Space between lines</h3>
        <p class="text-sm text-muted-foreground">Headings use tighter line heights than paragraphs. These are the defaults in the shared UI stylesheet.</p>
        <table class="w-full text-left text-sm">
          <caption class="sr-only">Default line-height ratios for headings and body copy</caption>
          <thead><tr class="border-b border-border/60"><th scope="col" class="py-3 font-semibold">Text</th><th scope="col" class="py-3 text-right font-semibold">Line height</th></tr></thead>
          <tbody>
            <tr class="border-b border-border/60"><th scope="row" class="py-3 font-normal">Heading 1</th><td class="py-3 text-right"><code>1.15</code></td></tr>
            <tr class="border-b border-border/60"><th scope="row" class="py-3 font-normal">Heading 2</th><td class="py-3 text-right"><code>1.25</code></td></tr>
            <tr class="border-b border-border/60"><th scope="row" class="py-3 font-normal">Heading 3</th><td class="py-3 text-right"><code>1.3</code></td></tr>
            <tr class="border-b border-border/60"><th scope="row" class="py-3 font-normal">Heading 4</th><td class="py-3 text-right"><code>1.4</code></td></tr>
            <tr class="border-b border-border/60"><th scope="row" class="py-3 font-normal">Headings 5 and 6</th><td class="py-3 text-right"><code>1.5</code></td></tr>
            <tr class="border-b border-border/60"><th scope="row" class="py-3 font-normal">Body copy</th><td class="py-3 text-right"><code>1.65</code></td></tr>
            <tr><th scope="row" class="py-3 font-normal">Reading copy, <code>leading-relaxed</code></th><td class="py-3 text-right"><code>1.625</code></td></tr>
          </tbody>
        </table>
      </div>
      <div class="flex flex-col gap-3 border-t border-border/60 pt-6">
        <p class="font-semibold">Line height is a ratio, not a gap.</p>
        <p class="text-sm text-muted-foreground">At a 16px font size, body line height 1.65 creates a 26.4px line box. It does not add space below the paragraph.</p>
        <p class="text-sm text-muted-foreground">Keep reading width to <code>max-w-xl</code> or <code>max-w-2xl</code>. Tailwind type-size and line-height utilities can override the global ratios, so check them when scaling headings.</p>
      </div>
    </div>
  </div>
</section>

<section id="writing" class="grid scroll-mt-32 gap-8 border-b border-border/60 py-16 md:grid-cols-2 md:gap-16 md:py-24" aria-labelledby="writing-title">
  <div class="flex max-w-xl flex-col gap-3">
    <p class="text-xs font-medium uppercase tracking-widest text-muted-foreground">05 / Writing</p>
    <h2 id="writing-title">Say it clearly.</h2>
    <p class="leading-relaxed text-muted-foreground">Our words should be as considered as our interfaces. Write short, direct sentences in plain language. Say each thing once.</p>
  </div>
  <div class="flex flex-col gap-5">
    <div class="flex flex-col gap-1 border-b border-border/60 pb-5"><p class="font-semibold">Be specific</p><p class="text-sm text-muted-foreground">Describe what something does. Avoid filler and inflated claims.</p></div>
    <div class="flex flex-col gap-1 border-b border-border/60 pb-5"><p class="font-semibold">Write for the reader</p><p class="text-sm text-muted-foreground">Use British spelling. Explain unfamiliar terms and keep instructions direct.</p></div>
    <div class="flex flex-col gap-1"><p class="font-semibold">Make actions clear</p><p class="text-sm text-muted-foreground">Use labels such as “Download the logo” or “Open the app”.</p></div>
  </div>
</section>

<section id="resources" class="flex scroll-mt-32 flex-col gap-8 py-16 md:py-24" aria-labelledby="resources-title">
  <div class="flex max-w-2xl flex-col gap-3">
    <p class="text-xs font-medium uppercase tracking-widest text-muted-foreground">06 / Ready to use</p>
    <h2 id="resources-title">The files you came for.</h2>
    <p class="leading-relaxed text-muted-foreground">Original artwork and the full design reference. The brand guide is generated from the repository documentation with every build.</p>
  </div>
  <div class="grid gap-x-12 sm:grid-cols-2">
    {#each resources as resource}
      <div class="flex items-center justify-between gap-4 border-b border-border/60 py-5">
        <div class="flex min-w-0 flex-col gap-1"><p class="font-semibold">{resource.title}</p><p class="text-sm text-muted-foreground">{resource.detail}</p></div>
        <Button href={resource.href} download={resource.filename} variant="ghost" size="icon" aria-label={`Download ${resource.title}`}><Icon icon="fa6-solid:download" /></Button>
      </div>
    {/each}
  </div>
</section>
