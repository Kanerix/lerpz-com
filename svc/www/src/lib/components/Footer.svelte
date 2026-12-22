<script lang="ts">
import { SiteFooter, type SiteFooterGroup } from "@lerpz/ui";
import { asset, resolve } from "$app/paths";
import { site } from "$lib/config.js";

const groups: SiteFooterGroup[] = [
    {
        label: "Product",
        links: [
            { label: "Platform", href: resolve("/#platform") },
            { label: "Open the app", href: site.appUrl },
        ],
    },
    {
        label: "Company",
        links: [
            { label: "About", href: resolve("/about") },
            { label: "Contact", href: resolve("/contact") },
        ],
    },
    {
        label: "Resources",
        links: [
            { label: "Portfolio", href: site.portfolioUrl },
            { label: "GitHub", href: site.githubUrl },
            { label: "Email me", href: `mailto:${site.contactEmail}` },
            {
                label: "Lerpz source code on GitHub",
                href: site.githubUrl,
                icon: "fa6-brands:github",
                external: true,
            },
        ],
    },
];
</script>

<SiteFooter
    name="Lerpz"
    homeHref={resolve("/")}
    logoSrc={asset("/lerpz.svg")}
    description="Independent software. Built in the open, from the interface to the infrastructure."
    {groups}
    copyright={`© 2026 ${site.name}. All rights reserved.`}
    note="A little room for what comes next."
/>
