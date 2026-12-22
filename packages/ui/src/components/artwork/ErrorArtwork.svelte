<script lang="ts">
import access from "../../assets/artwork-error-access.svg?raw";
import notFound from "../../assets/artwork-error-not-found.svg?raw";
import rateLimit from "../../assets/artwork-error-rate-limit.svg?raw";
import timeout from "../../assets/artwork-error-timeout.svg?raw";
import unavailable from "../../assets/artwork-error-unavailable.svg?raw";
import { cn } from "../../lib/utils.js";

let {
    status = 404,
    class: className,
}: {
    status?: number;
    class?: string;
} = $props();
const artwork = $derived(
    status === 404
        ? notFound
        : status === 401 || status === 403
          ? access
          : status === 408 || status === 504
            ? timeout
            : status === 429
              ? rateLimit
              : unavailable,
);
</script>

<div
    aria-hidden="true"
    class={cn("error-artwork aspect-[6/5] w-full", className)}
>
    {@html artwork}
</div>

<style>
.error-artwork :global(svg) {
    display: block;
    width: 100%;
    height: 100%;
}
</style>
