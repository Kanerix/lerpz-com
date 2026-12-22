<script lang="ts">
import Icon from "@iconify/svelte";
import type { HTMLButtonAttributes } from "svelte/elements";
import { cn } from "../../lib/utils.js";
import Button from "../button/Button.svelte";
import { useSidebar } from "./context.svelte.js";

let { class: className, ...rest }: HTMLButtonAttributes = $props();
const sidebar = useSidebar();
</script>

<Button
    data-slot="sidebar-trigger"
    type="button"
    variant="ghost"
    size="icon"
    class={cn("size-11", className)}
    aria-label="Toggle sidebar"
    aria-expanded={sidebar.isMobile ? sidebar.openMobile : sidebar.open}
    onclick={() => sidebar.toggleSidebar()}
    {...rest}
>
    <Icon icon="fa6-solid:bars" class="size-5" aria-hidden="true" />
</Button>
