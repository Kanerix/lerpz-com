<script lang="ts">
import { ShellAction, SiteHeader } from "@lerpz/ui";
import { browser } from "$app/environment";
import { asset, resolve } from "$app/paths";
import { page } from "$app/state";
import { site } from "$lib/config.js";

const links = [
    { label: "Platform", href: resolve("/#platform") },
    { label: "About", href: resolve("/about") },
    { label: "Contact", href: resolve("/contact") },
    { label: "Brand centre", href: site.brandUrl, external: true },
    { label: "Portfolio", href: site.portfolioUrl, external: true },
];
</script>

<SiteHeader
    name="Lerpz"
    homeHref={resolve("/")}
    logoSrc={asset("/lerpz.svg")}
    {links}
    currentPath={page.url.pathname + (browser ? page.url.hash : "")}
>
    {#snippet actions()}
        <ShellAction href={site.appUrl}>Open the app</ShellAction>
    {/snippet}
</SiteHeader>
