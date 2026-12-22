<script lang="ts">
import { Button, ShellAction, SiteHeader } from "@lerpz/ui";
import { browser } from "$app/environment";
import { asset, resolve } from "$app/paths";
import { page } from "$app/state";
import { msalStore } from "$lib/auth/msal.svelte.js";

const links = [
    { label: "Tools", href: resolve("/#tools") },
    { label: "Status", href: resolve("/status") },
];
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

<SiteHeader
    name="Lerpz AI"
    homeHref={resolve("/")}
    logoSrc={asset("/lerpz.svg")}
    {links}
    currentPath={page.url.pathname + (browser ? page.url.hash : "")}
>
    {#snippet actions()}
        {#if isAuthenticated}
            <ShellAction href={resolve("/ai/chats")}
                >Open the workspace</ShellAction
            >
        {:else}
            <ShellAction disabled={signingIn} busy={signingIn} onclick={signIn}
                >{signingIn ? "Signing in…" : "Sign in"}</ShellAction
            >
        {/if}
    {/snippet}
    {#snippet mobileActions()}
        {#if isAuthenticated}
            <ShellAction href={resolve("/ai/chats")}>Dashboard</ShellAction>
            <Button variant="ghost" onclick={() => msalStore.switchAccount()}
                >Switch account</Button
            >
            <Button
                variant="destructive"
                onclick={() => msalStore.logoutRedirect()}
                >Sign out</Button
            >
        {:else}
            <ShellAction disabled={signingIn} busy={signingIn} onclick={signIn}
                >{signingIn ? "Signing in…" : "Sign in"}</ShellAction
            >
        {/if}
    {/snippet}
</SiteHeader>
