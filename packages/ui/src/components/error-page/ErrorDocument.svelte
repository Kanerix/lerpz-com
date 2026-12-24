<script lang="ts">
let {
    siteName,
    homeHref,
    homeLabel = "Go home",
    supportHref,
    supportLabel = "Get help",
    logoMarkup,
    artworkMarkup,
    retryHref = "",
}: {
    siteName: string;
    homeHref: string;
    homeLabel?: string;
    supportHref: string;
    supportLabel?: string;
    logoMarkup: string;
    artworkMarkup: string;
    retryHref?: string;
} = $props();
</script>

<svelte:head>
    <meta name="viewport" content="width=device-width, initial-scale=1">
    <meta name="robots" content="noindex">
    <title>Page unavailable | {siteName}</title>
</svelte:head>

<header>
    <div class="header-row container">
        <a href={homeHref} class="brand">
            <span class="logo" aria-hidden="true">{@html logoMarkup}</span>
            <span>{siteName}</span>
        </a>
    </div>
</header>
<main class="container">
    <section class="error-page">
        <div class="content">
            <div class="intro">
                <p class="status">Error %sveltekit.status%</p>
                <h1>This page could not be loaded</h1>
                <p class="description">
                    Try again, or return to the home page. If the problem
                    continues, use the help link below.
                </p>
            </div>
            <div class="actions">
                <a href={retryHref} class="action primary" data-sveltekit-reload
                    >Try again</a
                >
                <a href={homeHref} class="action">{homeLabel}</a>
            </div>
            <a href={supportHref} class="support">{supportLabel}</a>
        </div>
        <div class="artwork" aria-hidden="true">
            {@html artworkMarkup}
            <span class="error-code">%sveltekit.status%</span>
        </div>
    </section>
</main>

<style>
:global(:root) {
    --background: #f5f7fb;
    --foreground: #172338;
    --card: #ffffff;
    --secondary: #e8eef8;
    --muted: #edf1f8;
    --muted-foreground: #596b84;
    --primary: #245eea;
    --primary-foreground: #ffffff;
    --border: #d9e1ed;
    --chart-2: #0d9488;
    --chart-3: #ed8d77;
    color-scheme: light;
    font-family:
        "Recursive", system-ui, -apple-system, BlinkMacSystemFont, "Segoe UI",
        sans-serif;
    line-height: 1.65;
    color: var(--foreground);
    background: var(--background);
}
:global(*) {
    box-sizing: border-box;
    font-variation-settings:
        "MONO" 0,
        "CASL" 0,
        "slnt" 0,
        "CRSV" 0;
}
:global(body) {
    margin: 0;
}
.container {
    width: 100%;
    max-width: 72rem;
    margin-inline: auto;
    padding-inline: 1.25rem;
}
header {
    min-height: 5rem;
    border-bottom: 1px solid var(--border);
}
.header-row {
    display: flex;
    min-height: calc(5rem - 1px);
    align-items: center;
    padding-block: 0.75rem;
}
.brand {
    display: inline-flex;
    min-width: 0;
    min-height: 2.75rem;
    align-items: center;
    gap: 0.75rem;
    color: var(--foreground);
    font-size: 1.125rem;
    font-weight: 600;
    text-decoration: none;
}
.logo {
    display: inline-flex;
    width: 2rem;
    height: 2rem;
    flex-shrink: 0;
}
.logo :global(svg) {
    width: 100%;
    height: 100%;
}
main {
    display: flex;
    min-height: calc(100svh - 5rem);
    align-items: center;
}
.error-page {
    display: grid;
    width: 100%;
    min-width: 0;
    grid-template-columns: minmax(0, 1fr);
    align-items: center;
    gap: 2rem;
    padding-block: clamp(3rem, 2rem + 3vw, 5rem);
}
.content {
    display: flex;
    min-width: 0;
    flex-direction: column;
    align-items: flex-start;
    gap: 1.5rem;
}
.intro {
    display: flex;
    min-width: 0;
    max-width: 36rem;
    flex-direction: column;
    gap: 1rem;
}
h1,
p {
    margin: 0;
}
h1 {
    max-width: 100%;
    font-size: clamp(2rem, 1.5rem + 1.5vw, 3rem);
    font-weight: 600;
    line-height: 1.2;
    letter-spacing: -0.025em;
    overflow-wrap: anywhere;
}
.status {
    font-family: ui-monospace, monospace;
    font-size: 0.75rem;
    font-weight: 500;
    line-height: 1.6;
    letter-spacing: 0.1em;
    text-transform: uppercase;
    color: var(--muted-foreground);
}
.description {
    max-width: 32rem;
    color: var(--muted-foreground);
    overflow-wrap: anywhere;
}
.actions {
    display: flex;
    max-width: 100%;
    flex-wrap: wrap;
    gap: 0.75rem;
}
.action {
    display: inline-flex;
    min-width: 0;
    max-width: 100%;
    min-height: 2.75rem;
    align-items: center;
    justify-content: center;
    padding: 0.625rem 1.25rem;
    border: 1px solid var(--border);
    border-radius: 0.75rem;
    background: var(--card);
    color: var(--foreground);
    font-size: 0.875rem;
    font-weight: 500;
    text-align: center;
    text-decoration: none;
    overflow-wrap: anywhere;
}
.primary {
    border-color: transparent;
    background: var(--primary);
    color: var(--primary-foreground);
}
.support {
    display: inline-flex;
    min-height: 2.75rem;
    align-items: center;
    color: var(--muted-foreground);
    font-size: 0.875rem;
    text-underline-offset: 0.25em;
    overflow-wrap: anywhere;
}
a:focus-visible {
    outline: 2px solid var(--primary);
    outline-offset: 4px;
}
.artwork {
    position: relative;
    isolation: isolate;
    min-width: 0;
    overflow: hidden;
    border: 1px solid var(--border);
    border-radius: 1rem;
    background: var(--card);
}
.artwork :global(svg) {
    display: block;
    width: 100%;
    height: auto;
}
.error-code {
    position: absolute;
    right: 0;
    bottom: 1rem;
    left: 0;
    padding-inline: 1.5rem;
    font-size: clamp(4rem, 12vw, 8rem);
    line-height: 1;
    font-weight: 600;
    letter-spacing: -0.025em;
    text-align: center;
}
@media (min-width: 40rem) {
    .container {
        padding-inline: 2rem;
    }
    .error-code {
        bottom: 1.5rem;
    }
}
@media (min-width: 64rem) {
    .error-page {
        grid-template-columns: minmax(0, 1fr) minmax(0, 1fr);
        gap: 3rem;
    }
}
@media (prefers-color-scheme: dark) {
    :global(:root) {
        --background: #0d1422;
        --foreground: #eaf0fc;
        --card: #141f32;
        --secondary: #1e2d45;
        --muted: #172338;
        --muted-foreground: #9caec8;
        --primary: #85b4ff;
        --primary-foreground: #0b2047;
        --border: #2b3b56;
        --chart-2: #5ad5c2;
        --chart-3: #f4ab99;
        color-scheme: dark;
    }
}
@media (forced-colors: active) {
    :global(:root) {
        --background: Canvas;
        --foreground: CanvasText;
        --card: Canvas;
        --muted-foreground: CanvasText;
        --primary: LinkText;
        --primary-foreground: Canvas;
        --border: CanvasText;
    }
    .artwork {
        display: none;
    }
    .error-page {
        grid-template-columns: minmax(0, 1fr);
    }
    .action {
        color: LinkText;
        background: Canvas;
        border-color: LinkText;
    }
    a:focus-visible {
        outline-color: Highlight;
    }
}
</style>
