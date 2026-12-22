<script lang="ts">
import { ErrorPage, SiteHeader, SiteShell } from "@lerpz/ui";
import { resolve } from "$app/paths";
import { page } from "$app/state";

const accessError = $derived(page.status === 401 || page.status === 403);
</script>

<SiteShell mainId="error-content">
    {#snippet header()}
        <SiteHeader
            name="Lerpz AI"
            homeHref={resolve("/")}
            links={[]}
            currentPath={page.url.pathname}
        />
    {/snippet}
    <ErrorPage
        status={page.status}
        siteName="Lerpz AI"
        retryHref={page.url.href}
        homeHref={resolve("/")}
        homeLabel="Back to Lerpz AI"
        supportHref={accessError ? resolve("/login") : resolve("/status")}
        supportLabel={accessError ? "Sign in" : "Check service status"}
    />
</SiteShell>
