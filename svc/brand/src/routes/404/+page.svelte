<script lang="ts">
import { ErrorPage } from "@lerpz/ui";
import { resolve } from "$app/paths";
</script>

<ErrorPage
    status={404}
    siteName="Lerpz brand centre"
    homeHref={resolve("/")}
    homeLabel="Back to the brand centre"
    supportHref="mailto:kas@lerpz.com"
    supportLabel="Ask about the brand"
/>
