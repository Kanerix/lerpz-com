<script lang="ts">
import type { Snippet } from "svelte";
import { SidebarContext, setSidebarContext } from "./context.svelte.js";

let { children }: { children?: Snippet } = $props();
let provider = $state<HTMLDivElement>();
let fontProbe = $state<HTMLSpanElement>();

const ctx = new SidebarContext();
setSidebarContext(ctx);

$effect(() => {
    if (!provider || !fontProbe) return;
    const container = provider;
    const probe = fontProbe;
    const update = () => {
        const mobile =
            container.getBoundingClientRect().width <
            48 * probe.getBoundingClientRect().width;
        if (mobile !== ctx.isMobile) {
            ctx.setOpenMobile(false);
            ctx.setHovered(false);
            ctx.isMobile = mobile;
        }
    };
    const observer = new ResizeObserver(update);
    observer.observe(container);
    observer.observe(probe);
    update();
    return () => observer.disconnect();
});
</script>

<div
    bind:this={provider}
    data-slot="sidebar-provider"
    data-state={ctx.state}
    style="--sidebar-width: 18rem; --sidebar-width-icon: 3rem;"
    class="group/sidebar-wrapper relative flex min-h-screen w-full min-w-0"
>
    <span
        bind:this={fontProbe}
        aria-hidden="true"
        class="pointer-events-none invisible absolute h-px w-[1em]"
    ></span>
    {@render children?.()}
</div>
