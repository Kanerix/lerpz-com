<script lang="ts">
import { Button } from "@lerpz/ui";
import { resolve } from "$app/paths";
import { page } from "$app/state";
</script>

<svelte:head><title>{page.status} | Lerpz brand centre</title></svelte:head>

<section class="flex flex-col items-start gap-6 py-24">
  <p class="text-sm text-muted-foreground">{page.status}</p>
  <h1>{page.status === 404 ? "This page does not exist." : "This page could not be loaded."}</h1>
  <p class="text-muted-foreground">Find the guidelines and assets on the brand centre home page.</p>
  <Button href={resolve("/")} variant="outline">Back to the brand centre</Button>
</section>
