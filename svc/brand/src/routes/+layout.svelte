<script lang="ts">
import Icon from "@iconify/svelte";
import { Button } from "@lerpz/ui";
import { ModeWatcher } from "mode-watcher";
import type { Snippet } from "svelte";
import { asset, resolve } from "$app/paths";
import ThemeButton from "$lib/components/ThemeButton.svelte";
import "../app.css";

let { children }: { children: Snippet } = $props();

const links = [
    { label: "Logo", href: "#logo" },
    { label: "Colours", href: "#colours" },
    { label: "Typography", href: "#typography" },
    { label: "Spacing", href: "#spacing" },
    { label: "Resources", href: "#resources" },
];
</script>

<ModeWatcher />

<a href="#main" class="fixed left-4 top-4 z-50 rounded-lg bg-background px-4 py-2 ring-2 ring-ring -translate-y-24 focus:translate-y-0">
  Skip to content
</a>

<div class="flex min-h-screen flex-col">
  <header class="sticky top-0 z-40 border-b border-border/60 bg-background/95 backdrop-blur-md">
    <div class="mx-auto flex max-w-5xl flex-wrap items-center justify-between gap-x-6 gap-y-2 px-4 py-3">
      <a href={resolve("/")} class="flex items-center gap-3 rounded-lg focus-visible:outline-2 focus-visible:outline-offset-4 focus-visible:outline-ring" aria-label="Lerpz brand centre home">
        <img src={asset("/lerpz.svg")} alt="" class="size-8" width="32" height="32" />
        <span class="flex flex-col leading-tight">
          <span class="font-semibold tracking-tight">Lerpz</span>
          <span class="text-xs text-muted-foreground">Brand centre</span>
        </span>
      </a>
      <div class="flex items-center gap-2">
        <Button href="https://lerpz.com" variant="ghost" size="sm">
          Company site
          <Icon icon="fa6-solid:arrow-up-right-from-square" class="size-3" />
        </Button>
        <ThemeButton />
      </div>
      <nav aria-label="Brand guidelines" class="flex w-full flex-wrap items-center gap-x-5 gap-y-2 border-t border-border/60 pt-2 text-sm md:order-none md:w-auto md:border-0 md:pt-0">
        {#each links as link}
          <a href={`${resolve("/")}${link.href}`} class="rounded-sm text-muted-foreground hover:text-foreground focus-visible:outline-2 focus-visible:outline-offset-4 focus-visible:outline-ring">{link.label}</a>
        {/each}
      </nav>
    </div>
  </header>

  <main id="main" tabindex="-1" class="mx-auto w-full max-w-5xl flex-1 px-4">
    {@render children()}
  </main>

  <footer class="border-t border-border/60">
    <div class="mx-auto flex max-w-5xl flex-col justify-between gap-4 px-4 py-8 text-sm sm:flex-row">
      <p>Lerpz brand centre</p>
      <p class="text-muted-foreground">Questions about the brand? <a href="mailto:kas@lerpz.com" class="rounded-sm text-foreground underline underline-offset-4 focus-visible:outline-2 focus-visible:outline-offset-4 focus-visible:outline-ring">Contact Lerpz</a></p>
    </div>
  </footer>
</div>
