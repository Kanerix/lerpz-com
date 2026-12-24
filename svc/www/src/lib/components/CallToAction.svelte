<script lang="ts">
import Icon from "@iconify/svelte";
import { Button } from "@lerpz/ui";
import { site } from "$lib/config.js";
</script>

<section class="page-section reveal border-border flex flex-col gap-8 border-t">
    <div
        class="flex min-w-0 flex-col flex-wrap gap-8 lg:flex-row lg:items-end lg:justify-between lg:gap-12"
    >
        <div class="flex max-w-2xl min-w-0 flex-col gap-5">
            <h2 class="section-heading">What will you make of it?</h2>
            <p class="text-muted-foreground max-w-lg text-lg leading-relaxed">
                Ask me for access and I'll add your account. If the app is off,
                I can switch it on too.
            </p>
        </div>
        <div
            class="flex max-w-full min-w-0 shrink-0 flex-wrap items-center gap-3"
        >
            <Button size="lg" href={site.requestAccessUrl}
                >Ask for access
                <Icon icon="fa6-solid:arrow-right" class="size-4" /></Button
            >
            <Button variant="outline" size="lg" href={site.appUrl}
                >Open the app</Button
            >
        </div>
    </div>
</section>
