<script lang="ts">
import { ErrorPage } from "@lerpz/ui";
import { resolve } from "$app/paths";
import { page } from "$app/state";

let {
    status = 404,
    title,
    description,
}: {
    status?: number;
    title?: string;
    description?: string;
} = $props();
</script>

<ErrorPage
    {status}
    {title}
    {description}
    siteName="Lerpz"
    retryHref={page.url.href}
    homeHref={resolve("/")}
    homeLabel="Back to Lerpz"
    supportHref={resolve("/contact")}
    supportLabel="Contact Lerpz"
/>
