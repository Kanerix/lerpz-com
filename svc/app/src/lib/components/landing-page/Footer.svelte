<script lang="ts">
import { SiteFooter, type SiteFooterGroup } from "@lerpz/ui";
import { asset, resolve } from "$app/paths";
import { publicEnv } from "$lib/env.js";

const groups: SiteFooterGroup[] = [
    {
        label: "Product",
        links: [
            { label: "Status", href: resolve("/status") },
            {
                label: "API Reference",
                href: `${publicEnv.PUBLIC_API_URL}/scalar`,
            },
            { label: "Open the workspace", href: resolve("/ai/chats") },
        ],
    },
    {
        label: "Company",
        links: [
            { label: "About", href: resolve("/about") },
            { label: "Contact", href: resolve("/contact") },
            {
                label: "GitHub",
                href: "https://github.com/lerpz",
                icon: "fa6-brands:github",
                external: true,
            },
            { label: "Part of Lerpz ↗", href: "https://lerpz.com" },
        ],
    },
    {
        label: "Legal",
        links: [
            { label: "Privacy Policy", href: resolve("/legal/privacy") },
            { label: "Terms of Service", href: resolve("/legal/terms") },
            { label: "Cookie Policy", href: resolve("/legal/cookies") },
        ],
    },
];
</script>

<SiteFooter
    name="Lerpz AI"
    homeHref={resolve("/")}
    logoSrc={asset("/lerpz.svg")}
    description="The AI portal for your organisation. Maintained centrally so everyone works from the same tooling."
    {groups}
    copyright="© 2026 Lerpz AI. All rights reserved."
    note="Your next starting point. Make room for an idea."
/>
