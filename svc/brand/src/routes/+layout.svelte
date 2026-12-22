<script lang="ts">
import {
    ShellAction,
    SiteFooter,
    type SiteFooterGroup,
    SiteHeader,
    SiteShell,
} from "@lerpz/ui";
import { ModeWatcher } from "mode-watcher";
import type { Snippet } from "svelte";
import { browser } from "$app/environment";
import { asset, resolve } from "$app/paths";
import { page } from "$app/state";
import "../app.css";

let { children }: { children: Snippet } = $props();
const links = [
    { label: "Logo", href: `${resolve("/")}#logo` },
    { label: "Colours", href: `${resolve("/")}#colours` },
    { label: "Typography", href: `${resolve("/")}#typography` },
    { label: "Spacing", href: `${resolve("/")}#spacing` },
    { label: "Writing", href: `${resolve("/")}#writing` },
    { label: "Artwork", href: `${resolve("/")}#artwork` },
    { label: "Resources", href: `${resolve("/")}#resources` },
];
const groups: SiteFooterGroup[] = [
    { label: "Explore", links },
    {
        label: "Connect",
        links: [
            { label: "Company site ↗", href: "https://lerpz.com" },
            { label: "Brand questions ↗", href: "mailto:kas@lerpz.com" },
        ],
    },
];
</script>

<svelte:head>
    <title>Brand centre | Lerpz</title>
</svelte:head>

<ModeWatcher />
<SiteShell {children} mainId="main">
    {#snippet header()}
        <SiteHeader
            name="Lerpz brand centre"
            homeHref={resolve("/")}
            logoSrc={asset("/lerpz.svg")}
            {links}
            currentPath={page.url.pathname + (browser ? page.url.hash : "")}
            navigationLabel="Brand guidelines"
        >
            {#snippet actions()}
                <ShellAction href="https://lerpz.com">Company site</ShellAction>
            {/snippet}
        </SiteHeader>
    {/snippet}
    {#snippet footer()}
        <SiteFooter
            name="Lerpz brand centre"
            homeHref={resolve("/")}
            logoSrc={asset("/lerpz.svg")}
            description="The Lerpz identity. A shared language. An open canvas. For the products we build, the ideas we share, and the things you make with us."
            {groups}
            note="The foundations for what comes next."
        />
    {/snippet}
</SiteShell>
