<script lang="ts">
import { SiteShell } from "@lerpz/ui";
import type { Snippet } from "svelte";
import Footer from "$lib/components/landing-page/Footer.svelte";
import Header from "$lib/components/landing-page/Header.svelte";

let { children }: { children: Snippet } = $props();
</script>

<SiteShell {children}>
    {#snippet header()}
        <Header />
    {/snippet}
    {#snippet footer()}
        <Footer />
    {/snippet}
</SiteShell>
