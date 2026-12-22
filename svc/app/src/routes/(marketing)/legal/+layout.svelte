<script lang="ts">
import type { Snippet } from "svelte";
import { page } from "$app/state";

let { children }: { children: Snippet } = $props();

const legalLinks = [
    { label: "Privacy Policy", href: "/legal/privacy" },
    { label: "Terms of Service", href: "/legal/terms" },
    { label: "Cookie Policy", href: "/legal/cookies" },
];
</script>

<div class="enter flex flex-col gap-10 py-12 md:flex-row md:gap-16 md:py-16">
    <aside class="md:w-48 md:shrink-0">
        <nav class="flex flex-col gap-4 md:sticky md:top-24">
            <h2 class="section-label">Legal</h2>
            <ul class="flex flex-col gap-4">
                {#each legalLinks as link}
                    {@const active = page.url.pathname === link.href}
                    <li>
                        <a
                            href={link.href}
                            aria-current={active ? "page" : undefined}
                            class="text-lg transition-colors md:text-xl {active
                                ? "font-medium text-foreground"
                                : "text-muted-foreground hover:text-foreground"}"
                        >
                            {link.label}
                        </a>
                    </li>
                {/each}
            </ul>
        </nav>
    </aside>

    <div class="min-w-0 flex-1">
        {@render children()}
    </div>
</div>
