<script lang="ts">
import { ErrorPage } from "@lerpz/ui";
import { resolve } from "$app/paths";
import { page } from "$app/state";
</script>

<ErrorPage
    status={page.status}
    siteName="Lerpz brand centre"
    retryHref={page.url.href}
    homeHref={resolve("/")}
    homeLabel="Back to the brand centre"
    supportHref="mailto:kas@lerpz.com"
    supportLabel="Ask about the brand"
/>
