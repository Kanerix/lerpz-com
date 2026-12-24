<script lang="ts">
import { InteractionStatus } from "@azure/msal-browser";
import Icon from "@iconify/svelte";
import { BrandMark, Button, ProductArtwork, ThemeButton } from "@lerpz/ui";
import { goto } from "$app/navigation";
import { page } from "$app/state";
import {
    loadLegalConsent,
    storeLegalConsent,
} from "$lib/auth/legal-consent.js";
import { msalStore } from "$lib/auth/msal.svelte.js";

// Whether the user has agreed to the legal policies. Starts `false` so the
// server-rendered markup is stable, then hydrates from the persisted value so a
// returning user is pre-accepted and never has to tick the box again.
let legalAccepted = $state(false);

let signingIn = $state(false);

$effect(() => {
    legalAccepted = loadLegalConsent();
});

function toggleLegalConsent(accepted: boolean) {
    legalAccepted = accepted;
    storeLegalConsent(accepted);
}

const error = $derived(page.url.searchParams.get("error"));
const errorDescription = $derived(
    page.url.searchParams.get("error_description"),
);

// `page.url.searchParams.get` already decodes percent-encoding, but error
// descriptions coming from an OAuth redirect may still arrive with `+` for
// spaces and an extra layer of encoding. Decode defensively so a malformed
// value (e.g. a literal `%`) can never throw during render.
function safeDecode(value: string): string {
    try {
        return decodeURIComponent(value.replace(/\+/g, " "));
    } catch {
        return value.replace(/\+/g, " ");
    }
}

const description = $derived(
    errorDescription ? safeDecode(errorDescription) : null,
);

$effect(() => {
    if (
        msalStore.inProgress === InteractionStatus.None &&
        msalStore.accounts.length > 0 &&
        !error
    ) {
        goto("/ai/chats", { replaceState: true });
    }
});

async function handleLogin() {
    if (!legalAccepted) return;
    signingIn = true;
    try {
        await msalStore.loginRedirect();
    } catch {
        console.error("Login failed");
        signingIn = false;
    }
}

function dismissError() {
    goto("/login", { replaceState: true });
}
</script>

<svelte:head>
    <title>{error ? "Sign-in failed" : "Sign in"} | Lerpz AI</title>
</svelte:head>

<main
    class="login-layout bg-background min-h-svh min-w-0 p-4 wrap-anywhere sm:p-6"
>
    <section
        class="login-art border-border bg-card relative hidden min-h-128 overflow-hidden rounded-[2rem] border lg:flex"
        aria-labelledby="workspace-intro"
    >
        <div class="absolute inset-0" aria-hidden="true">
            <ProductArtwork scene="gateway" class="h-full w-full" />
        </div>
        <div
            class="relative z-10 flex w-full flex-col justify-between gap-10 p-8 xl:p-10"
        >
            <a
                href="/ai/chats"
                class="focus-visible:outline-ring flex min-h-11 w-fit items-center rounded-lg focus-visible:outline-2"
                aria-label="Lerpz AI home"
            >
                <BrandMark name="Lerpz AI" />
            </a>
            <div class="login-story reveal flex max-w-lg flex-col gap-6">
                <span
                    class="text-muted-foreground text-xs font-medium tracking-[0.18em] uppercase"
                    >Room for your next idea</span
                >
                <h2 id="workspace-intro" class="section-heading">
                    A clearer space.<br>A bigger possibility.
                </h2>
                <p
                    class="text-muted-foreground max-w-sm text-base leading-relaxed"
                >
                    Think through a question, create something new, or put an
                    agent to work. It starts here.
                </p>
                <div
                    class="border-border/70 text-muted-foreground flex flex-wrap items-center gap-x-6 gap-y-3 border-t pt-6 text-xs font-medium"
                >
                    <span class="flex items-center gap-2"
                        ><Icon
                            icon="fa6-regular:message"
                            class="size-3.5"
                        />Chat</span
                    >
                    <span class="flex items-center gap-2"
                        ><Icon
                            icon="fa6-regular:image"
                            class="size-3.5"
                        />Create</span
                    >
                    <span class="flex items-center gap-2"
                        ><Icon
                            icon="fa6-solid:robot"
                            class="size-3.5"
                        />Agents</span
                    >
                </div>
            </div>
        </div>
    </section>

    <section
        class="relative flex min-h-[calc(100svh-2rem)] max-w-full min-w-0 flex-col px-2 sm:min-h-[calc(100svh-3rem)] sm:px-6 lg:px-10"
    >
        <div
            class="flex max-w-full min-w-0 flex-wrap items-center justify-between gap-4 py-2"
        >
            <a
                href="/ai/chats"
                aria-label="Lerpz AI home"
                class="focus-visible:outline-ring flex min-h-11 max-w-full min-w-0 items-center rounded-md focus-visible:outline-2 lg:invisible"
            >
                <BrandMark name="Lerpz AI" />
            </a>
            <ThemeButton />
        </div>

        <div
            class="enter mx-auto flex w-full max-w-sm min-w-0 flex-1 flex-col justify-center gap-6 py-8"
        >
            <div class="flex flex-col gap-3">
                <span
                    class="text-muted-foreground text-xs font-medium tracking-[0.16em] uppercase"
                    >Your workspace awaits</span
                >
                <h1 class="page-title max-w-full min-w-0">Sign in</h1>
                <p class="text-muted-foreground text-sm leading-relaxed">
                    Sign in with your organisation account to pick up where your
                    ideas left off.
                </p>
            </div>

            <div class="flex flex-col gap-5">
                {#if error}
                    <div
                        role="alert"
                        class="border-destructive/50 bg-destructive/10 text-destructive flex flex-col gap-3 rounded-lg border px-4 py-3 text-sm"
                    >
                        <div class="flex items-start gap-2">
                            <Icon
                                icon="fa6-solid:circle-exclamation"
                                class="mt-0.5 size-4 shrink-0"
                            />
                            <div class="min-w-0 flex-1">
                                <p class="font-medium">Authentication failed</p>
                                <p class="text-destructive/80 mt-1 break-all">
                                    {description ??
                                        "Something went wrong while signing you in."}
                                </p>
                                <p
                                    class="text-destructive/60 mt-2 font-mono text-xs break-all"
                                >
                                    {error}
                                </p>
                            </div>
                        </div>
                        <Button
                            variant="outline"
                            size="sm"
                            onclick={dismissError}
                            class="border-destructive/40 text-destructive hover:bg-destructive/10 hover:text-destructive w-full bg-transparent text-xs"
                        >
                            Dismiss
                        </Button>
                    </div>
                {/if}

                <div
                    class="border-border bg-card text-muted-foreground hover:border-ring/40 flex items-start gap-3 rounded-xl border px-4 py-4 text-left text-sm transition-colors"
                >
                    <input
                        id="legal-consent"
                        type="checkbox"
                        aria-describedby="legal-policies"
                        checked={legalAccepted}
                        onchange={(e) =>
                            toggleLegalConsent(e.currentTarget.checked)}
                        class="border-input accent-primary focus-visible:outline-ring mt-3 size-5 shrink-0 rounded focus-visible:outline-2 focus-visible:outline-offset-2"
                    >
                    <div class="flex min-w-0 flex-col gap-2 leading-relaxed">
                        <label
                            for="legal-consent"
                            class="flex min-h-11 max-w-full min-w-0 cursor-pointer items-center font-medium"
                            >I agree to the legal policies.</label
                        >
                        <p id="legal-policies">
                            Read the
                            <a
                                href="/legal/terms"
                                class="text-foreground hover:text-primary focus-visible:outline-ring inline-flex min-h-11 max-w-full min-w-0 items-center rounded-sm font-medium underline underline-offset-4 focus-visible:outline-2"
                                >Terms of Service</a
                            >,
                            <a
                                href="/legal/privacy"
                                class="text-foreground hover:text-primary focus-visible:outline-ring inline-flex min-h-11 max-w-full min-w-0 items-center rounded-sm font-medium underline underline-offset-4 focus-visible:outline-2"
                                >Privacy Policy</a
                            >, and
                            <a
                                href="/legal/cookies"
                                class="text-foreground hover:text-primary focus-visible:outline-ring inline-flex min-h-11 max-w-full min-w-0 items-center rounded-sm font-medium underline underline-offset-4 focus-visible:outline-2"
                                >Cookie Policy</a
                            >.
                        </p>
                    </div>
                </div>

                <Button
                    size="lg"
                    onclick={handleLogin}
                    disabled={signingIn ||
                        msalStore.inProgress !== InteractionStatus.None ||
                        !legalAccepted}
                    class="surface-interactive min-h-12 w-full gap-3 rounded-xl"
                    aria-busy={signingIn}
                >
                    {#if signingIn}
                        <Icon
                            icon="fa6-solid:spinner"
                            class="size-4 animate-spin motion-reduce:animate-none"
                        />
                    {:else}
                        <svg
                            xmlns="http://www.w3.org/2000/svg"
                            viewBox="0 0 23 23"
                            class="size-4"
                            aria-hidden="true"
                        >
                            <path fill="#f35325" d="M1 1h10v10H1z" />
                            <path fill="#81bc06" d="M12 1h10v10H12z" />
                            <path fill="#05a6f0" d="M1 12h10v10H1z" />
                            <path fill="#ffba08" d="M12 12h10v10H12z" />
                        </svg>
                    {/if}
                    {signingIn ? "Signing in…" : "Sign in with Microsoft"}
                </Button>
                <p
                    class="text-muted-foreground text-center text-xs leading-relaxed"
                >
                    Your organisation's policies also apply when you sign in.
                </p>
            </div>

            <div
                class="border-border/70 text-muted-foreground flex items-center justify-center gap-2 border-t pt-6 text-xs"
            >
                <Icon icon="fa6-solid:shield-halved" class="size-3.5" />
                Secured by Microsoft Entra ID
            </div>
        </div>
    </section>
</main>

<style>
.login-layout {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    gap: 1.5rem;
}

.login-art {
    isolation: isolate;
}

.login-story {
    border-radius: 1rem;
    background: color-mix(in oklab, var(--card) 82%, transparent);
    box-shadow: 0 0 4rem 3rem color-mix(in oklab, var(--card) 82%, transparent);
    backdrop-filter: blur(8px);
}

@media (min-width: 64rem) {
    .login-layout {
        grid-template-columns: minmax(0, 1.12fr) minmax(0, 1fr);
    }
}
</style>
