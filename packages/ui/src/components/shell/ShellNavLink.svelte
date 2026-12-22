<script lang="ts">
import Icon from "@iconify/svelte";
import { cn } from "../../lib/utils.js";
import type { ShellNavLinkProps } from "./shell-types.js";
import { shellNavLinkVariants } from "./shell-variants.js";

let { item, currentPath = "", class: className }: ShellNavLinkProps = $props();

const pathname = $derived(currentPath.split(/[?#]/)[0] ?? "");
const active = $derived(
    item.active ??
        (!item.external &&
            (item.href.includes("#")
                ? currentPath === item.href
                : pathname === item.href ||
                  (item.href !== "/" && pathname.startsWith(`${item.href}/`)))),
);
</script>

<a
    data-slot="shell-nav-link"
    href={item.href}
    target={item.external ? "_blank" : undefined}
    rel={item.external ? "noopener noreferrer" : undefined}
    download={item.download}
    aria-label={item.external
        ? `${item.label} (opens in a new tab)`
        : item.label}
    aria-current={active
        ? item.href.includes("#")
            ? "location"
            : "page"
        : undefined}
    class={cn(shellNavLinkVariants({ active }), className)}
>
    {#if item.icon}
        <Icon icon={item.icon} class="size-4 shrink-0" aria-hidden="true" />
    {/if}
    <span>{item.label}</span>
    {#if item.external}
        <Icon
            icon="fa6-solid:arrow-up-right-from-square"
            class="size-3 shrink-0"
            aria-hidden="true"
        />
        <span class="sr-only"> (opens in a new tab)</span>
    {/if}
</a>
