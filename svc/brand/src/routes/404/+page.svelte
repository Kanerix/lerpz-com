<script lang="ts">
import { Button } from "@lerpz/ui";
import { resolve } from "$app/paths";
</script>

<svelte:head>
  <title>Page not found | Lerpz brand centre</title>
  <meta name="robots" content="noindex" />
</svelte:head>

<section class="flex flex-col items-start gap-6 py-24">
  <p class="text-sm text-muted-foreground">404</p>
  <h1>This page does not exist.</h1>
  <p class="text-muted-foreground">Find the guidelines and assets on the brand centre home page.</p>
  <Button href={resolve("/")} variant="outline">Back to the brand centre</Button>
</section>
