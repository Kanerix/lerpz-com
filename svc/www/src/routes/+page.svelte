<script lang="ts">
import CallToAction from "$lib/components/CallToAction.svelte";
import CapabilitiesSection from "$lib/components/CapabilitiesSection.svelte";
import HeroSection from "$lib/components/HeroSection.svelte";
import PlatformSection from "$lib/components/PlatformSection.svelte";
import PortfolioSection from "$lib/components/PortfolioSection.svelte";
import { site } from "$lib/config.js";

const title = "Lerpz | One AI workspace";
</script>

<svelte:head>
    <title>{title}</title>
    <meta name="description" content={site.description}>
    <meta property="og:type" content="website">
    <meta property="og:url" content="https://lerpz.com/">
    <meta property="og:title" content={title}>
    <meta property="og:description" content={site.description}>
    <meta property="og:image" content="https://lerpz.com/icon-512.png">
</svelte:head>

<HeroSection />
<CapabilitiesSection />
<PlatformSection />
<PortfolioSection />
<CallToAction />
