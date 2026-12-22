<script lang="ts">
import { cn } from "../../lib/utils.js";

let {
    scene,
    class: className,
    title,
}: {
    scene: "identity";
    class?: string;
    title?: string;
} = $props();
</script>

<svg
    class={cn("block aspect-[6/5] w-full", className)}
    viewBox="0 0 600 500"
    fill="none"
    xmlns="http://www.w3.org/2000/svg"
    aria-hidden="true"
    focusable="false"
>
    {#if title}
        <title>{title}</title>
    {/if}
    {#if scene === "identity"}
        <path
            d="M48 64h504M48 160h504M48 340h504M48 436h504M72 40v420M360 40v420M528 40v420"
            stroke="var(--border)"
        />
        <rect
            x="96"
            y="88"
            width="240"
            height="228"
            rx="8"
            fill="var(--secondary)"
        />
        <path
            d="M112 144h208M112 284h208M132 112v188M300 112v188"
            stroke="var(--muted-foreground)"
            stroke-opacity=".3"
            stroke-dasharray="4 6"
        />
        <text
            x="116"
            y="268"
            fill="var(--foreground)"
            font-size="136"
            font-weight="600"
            letter-spacing="-10"
        >
            Aa
        </text>
        <g transform="translate(392 92) rotate(12)">
            <rect width="96" height="144" rx="6" fill="var(--chart-3)" />
            <path
                d="M16 112h64M16 124h40"
                stroke="var(--foreground)"
                stroke-opacity=".5"
                stroke-width="2"
            />
        </g>
        <g transform="translate(396 108) rotate(-8)">
            <rect width="96" height="144" rx="6" fill="var(--chart-2)" />
            <path
                d="M16 112h64M16 124h40"
                stroke="var(--foreground)"
                stroke-opacity=".5"
                stroke-width="2"
            />
        </g>
        <rect
            x="384"
            y="132"
            width="96"
            height="144"
            rx="6"
            fill="var(--primary)"
        />
        <path
            d="M400 244h64M400 256h40"
            stroke="var(--primary-foreground)"
            stroke-width="2"
        />
        <path
            d="M384 308h96M384 320h60"
            stroke="var(--muted-foreground)"
            stroke-width="3"
        />
        <rect
            x="96"
            y="364"
            width="72"
            height="48"
            rx="4"
            fill="var(--foreground)"
        />
        <rect
            x="180"
            y="364"
            width="156"
            height="48"
            rx="4"
            fill="var(--muted)"
            stroke="var(--border)"
        />
        <path
            d="M384 376h120M384 392h88M384 408h104"
            stroke="var(--muted-foreground)"
            stroke-width="3"
        />
        <path
            d="M60 52h24M72 40v24M516 448h24M528 436v24"
            stroke="var(--foreground)"
        />
    {/if}
</svg>
