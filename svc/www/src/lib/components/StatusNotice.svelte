<script lang="ts">
import Icon from "@iconify/svelte";
import { site } from "$lib/config.js";
</script>

<aside
    aria-label="Lerpz AI availability"
    class="border-border bg-muted/50 border-b"
>
    <div
        class="site-container flex flex-col gap-1 py-3 text-sm sm:flex-row sm:items-center sm:justify-between sm:gap-6"
    >
        <p
            class="text-muted-foreground flex items-start gap-2.5 leading-relaxed"
        >
            <Icon
                icon="fa6-solid:plug-circle-exclamation"
                class="mt-0.5 size-3.5 shrink-0"
                aria-hidden="true"
            />
            <span
                ><span class="text-foreground font-medium"
                    >Lerpz AI may be switched off.</span
                >
                I shut the cluster down when it's not in use to keep costs
                down.</span
            >
        </p>
        <a
            href={site.requestSwitchOnUrl}
            class="focus-visible:outline-ring ml-6 inline-flex min-h-11 w-fit shrink-0 items-center gap-2 rounded-sm font-medium underline underline-offset-4 hover:decoration-2 focus-visible:outline-2 focus-visible:outline-offset-4 sm:ml-0"
        >
            Ask me to switch it on
            <Icon
                icon="fa6-solid:arrow-right"
                class="size-3"
                aria-hidden="true"
            />
        </a>
    </div>
</aside>
