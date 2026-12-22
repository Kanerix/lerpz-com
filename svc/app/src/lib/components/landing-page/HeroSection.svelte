<script lang="ts">
import Icon from "@iconify/svelte";
import { Button, ProductArtwork } from "@lerpz/ui";
import { msalStore } from "$lib/auth/msal.svelte.js";

const isAuthenticated = $derived(msalStore.isAuthenticated);

let signingIn = $state(false);

async function signIn() {
    signingIn = true;
    try {
        await msalStore.loginRedirect();
    } finally {
        signingIn = false;
    }
}
</script>

<section
    class="grid min-w-0 grid-cols-1 gap-10 py-12 sm:py-16 lg:grid-cols-[minmax(0,1.1fr)_minmax(0,1fr)] lg:items-center lg:gap-8 lg:py-20"
>
    <div class="enter flex min-w-0 flex-col gap-6">
        <p class="section-label flex items-center gap-3">
            <span class="h-px w-8 bg-foreground/40"></span> Your AI workspace
        </p>
        <h1 class="display-title">Less switching.<br>More making.</h1>
        <p
            class="max-w-lg text-lg leading-relaxed text-muted-foreground sm:text-xl"
        >
            Think it through. Give it a shape. Bring it to life. Chat, images
            and video, together in one workspace for your organisation.
        </p>
        <div class="flex flex-wrap items-center gap-3">
            {#if isAuthenticated}
                <Button size="lg" href="/ai/chats">
                    Open your workspace
                    <Icon icon="fa6-solid:arrow-right" class="size-4" />
                </Button>
            {:else}
                <Button size="lg" disabled={signingIn} onclick={signIn}>
                    Sign in
                    {#if signingIn}
                        <Icon
                            icon="fa6-solid:spinner"
                            class="size-4 animate-spin"
                        />
                    {:else}
                        <Icon icon="fa6-solid:arrow-right" class="size-4" />
                    {/if}
                </Button>
            {/if}
            <Button variant="ghost" size="lg" href="/#tools"
                >Explore the tools
                <Icon icon="fa6-solid:arrow-down" class="size-3" /></Button
            >
        </div>
        <div
            class="flex flex-wrap gap-x-5 gap-y-2 border-t border-border pt-5 text-xs text-muted-foreground"
        >
            <span>Your work account</span><span>Shared models</span
            ><span>A place to pick up again</span>
        </div>
    </div>
    <figure
        class="enter relative isolate min-w-0 overflow-hidden rounded-3xl border border-border bg-card"
    >
        <ProductArtwork
            scene="workspace"
            class="absolute inset-0 h-full w-full"
        />
        <figcaption
            class="relative flex min-h-80 min-w-0 flex-col justify-between gap-8 p-6 wrap-anywhere sm:min-h-96 sm:p-8 lg:min-h-112"
        >
            <div class="flex flex-wrap items-center justify-between gap-4">
                <span class="section-label">Workspace layers</span>
                <span class="font-mono text-xs text-muted-foreground"
                    >FIG. 01</span
                >
            </div>
            <div class="flex flex-wrap items-end justify-between gap-4">
                <span
                    class="min-w-0 max-w-56 text-2xl font-medium leading-tight tracking-tight sm:text-3xl"
                    >Keep the idea together.</span
                >
                <span class="font-mono text-xs text-muted-foreground"
                    >Lerpz AI / Workspace</span
                >
            </div>
        </figcaption>
    </figure>
</section>
