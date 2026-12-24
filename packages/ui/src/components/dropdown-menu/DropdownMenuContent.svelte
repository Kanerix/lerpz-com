<script lang="ts">
import { Menu } from "@ark-ui/svelte/menu";
import { Portal } from "@ark-ui/svelte/portal";
import { getContext, type Snippet } from "svelte";
import { cn } from "../../lib/utils.js";
import { SIDEBAR_KEY, type SidebarContext } from "../sidebar/context.svelte.js";

let {
    class: className = "",
    children,
    ...rest
}: { class?: string; children?: Snippet; [key: string]: unknown } = $props();
const sidebar = getContext<SidebarContext | undefined>(SIDEBAR_KEY);
const portalContainer = $derived(
    sidebar?.isMobile && sidebar.openMobile
        ? (sidebar.drawer ?? undefined)
        : undefined,
);
</script>

{#key portalContainer}
    <Portal container={portalContainer}>
        <Menu.Positioner class="isolate z-50">
            <Menu.Content
                data-slot="dropdown-menu-content"
                class={cn(
                    "bg-popover text-popover-foreground z-50 min-w-48 p-1",
                    "rounded-lg border shadow-2xl outline-none",
                    "data-[state=open]:animate-in data-[state=open]:fade-in-0 data-[state=open]:zoom-in-95",
                    "data-[state=closed]:animate-out data-[state=closed]:fade-out-0 data-[state=closed]:zoom-out-95",
                    className,
                )}
                {...rest}
            >
                {@render children?.()}
            </Menu.Content>
        </Menu.Positioner>
    </Portal>
{/key}
