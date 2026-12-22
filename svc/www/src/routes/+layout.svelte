<script lang="ts">
import { SiteShell } from "@lerpz/ui";
import { ModeWatcher } from "mode-watcher";
import type { Snippet } from "svelte";
import Footer from "$lib/components/Footer.svelte";
import Header from "$lib/components/Header.svelte";
import StatusNotice from "$lib/components/StatusNotice.svelte";
import "../app.css";

let { children }: { children: Snippet } = $props();
</script>

<svelte:head>
    <title>Lerpz</title>
</svelte:head>

<ModeWatcher />
<SiteShell {children}>
    {#snippet header()}
        <Header />
    {/snippet}
    {#snippet notice()}
        <StatusNotice />
    {/snippet}
    {#snippet footer()}
        <Footer />
    {/snippet}
</SiteShell>
