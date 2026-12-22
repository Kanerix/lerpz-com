<script lang="ts">
import type { HTMLAttributes } from "svelte/elements";
import { cn } from "../../lib/utils.js";

let {
    variant = "orbit",
    animated = true,
    surface = "card",
    class: className,
    ...rest
}: HTMLAttributes<HTMLDivElement> & {
    variant?: "orbit" | "flow" | "landscape";
    animated?: boolean;
    surface?: "card" | "background";
} = $props();
const id = $props.id();
</script>

<div
    class={cn("relative isolate overflow-hidden aspect-[6/5]", className)}
    data-animated={animated}
    aria-hidden="true"
    style:--art-surface={`var(--${surface})`}
    {...rest}
>
    <svg
        viewBox="0 0 600 500"
        fill="none"
        xmlns="http://www.w3.org/2000/svg"
        preserveAspectRatio="xMidYMid slice"
        focusable="false"
    >
        <title>Lerpz {variant} artwork</title>
        {#if variant === "landscape"}
            <defs>
                <clipPath id={`${id}-landscape-frame`}>
                    <rect x="120" y="164" width="360" height="196" rx="8" />
                </clipPath>
            </defs>
        {/if}
        <path fill="var(--art-surface)" d="M0 0H600V500H0z" />
        <g class="art-form">
            <g transform="rotate(-4 300 250)">
                <rect
                    x="84"
                    y="80"
                    width="408"
                    height="372"
                    rx="10"
                    fill="var(--muted)"
                    stroke="var(--border)"
                />
            </g>
            <rect
                x="96"
                y="64"
                width="408"
                height="372"
                rx="10"
                fill="var(--card)"
                stroke="var(--border)"
            />
            <path
                d="M120 92h112M120 108h72"
                stroke="var(--muted-foreground)"
                stroke-width="2"
                stroke-opacity="0.6"
            />
            <path d="M120 132h360" stroke="var(--border)" />
            <path
                d="M452 92h28M452 100h18"
                stroke="var(--border)"
                stroke-width="2"
            />
            {#if variant === "orbit"}
                <circle
                    cx="300"
                    cy="256"
                    r="104"
                    stroke="var(--muted-foreground)"
                    stroke-width="2"
                />
                <path
                    d="M300 162v58M394 256h-38M300 350v-58M206 256h38"
                    stroke="var(--border)"
                    stroke-width="2"
                />
                <rect
                    x="244"
                    y="220"
                    width="112"
                    height="72"
                    rx="8"
                    fill="var(--secondary)"
                    stroke="var(--border)"
                />
                <path
                    d="M264 242h72M264 254h48M264 272h24"
                    stroke="var(--muted-foreground)"
                    stroke-width="2"
                    stroke-opacity="0.65"
                />
                <circle cx="300" cy="152" r="10" fill="var(--primary)" />
                <circle cx="404" cy="256" r="10" fill="var(--chart-2)" />
                <circle
                    cx="300"
                    cy="360"
                    r="10"
                    fill="var(--secondary)"
                    stroke="var(--muted-foreground)"
                    stroke-width="2"
                />
                <circle cx="196" cy="256" r="10" fill="var(--chart-3)" />
            {:else if variant === "flow"}
                <g
                    stroke="var(--muted-foreground)"
                    stroke-width="2"
                    stroke-linecap="round"
                    stroke-linejoin="round"
                >
                    <path d="M216 230h16q12 0 12 12v12q0 12 12 12" />
                    <path d="m250 260 6 6-6 6" />
                    <path d="M344 266h16q12 0 12 12v12q0 12 12 12" />
                    <path d="m378 296 6 6-6 6" />
                </g>
                <rect
                    x="128"
                    y="190"
                    width="88"
                    height="104"
                    rx="8"
                    fill="var(--muted)"
                    stroke="var(--border)"
                />
                <rect
                    x="256"
                    y="226"
                    width="88"
                    height="104"
                    rx="8"
                    fill="var(--card)"
                    stroke="var(--border)"
                />
                <rect
                    x="384"
                    y="262"
                    width="88"
                    height="104"
                    rx="8"
                    fill="var(--secondary)"
                    stroke="var(--border)"
                />
                <rect
                    x="144"
                    y="206"
                    width="20"
                    height="20"
                    rx="4"
                    fill="var(--chart-3)"
                />
                <rect
                    x="272"
                    y="242"
                    width="20"
                    height="20"
                    rx="4"
                    fill="var(--chart-2)"
                />
                <rect
                    x="400"
                    y="278"
                    width="20"
                    height="20"
                    rx="4"
                    fill="var(--primary)"
                />
                <path
                    d="M144 242h56M144 254h40M144 278h24M272 278h56M272 290h40M272 314h24M400 314h56M400 326h40M400 350h24"
                    stroke="var(--muted-foreground)"
                    stroke-width="2"
                    stroke-opacity="0.65"
                />
                <path
                    d="M154 166h36M282 202h36M410 238h36"
                    stroke="var(--border)"
                    stroke-width="2"
                />
            {:else}
                <g clip-path={`url(#${id}-landscape-frame)`}>
                    <rect
                        x="120"
                        y="164"
                        width="360"
                        height="196"
                        fill="var(--muted)"
                    />
                    <circle cx="418" cy="206" r="18" fill="var(--chart-3)" />
                    <path d="M120 246h360" stroke="var(--border)" />
                    <path
                        d="M120 284 192 240 252 276 326 230 408 278 480 256V360H120z"
                        fill="var(--secondary)"
                    />
                    <path
                        d="M120 306C184 306 208 268 272 278S378 324 480 284V360H120z"
                        fill="var(--chart-2)"
                        fill-opacity="0.2"
                    />
                    <path
                        d="M120 334C212 304 246 326 312 322S414 298 480 320V360H120z"
                        fill="var(--secondary)"
                    />
                    <path
                        d="M120 334C212 304 246 326 312 322S414 298 480 320"
                        stroke="var(--muted-foreground)"
                        stroke-width="2"
                        stroke-opacity="0.5"
                    />
                    <path
                        d="M144 188h84M144 200h52"
                        stroke="var(--muted-foreground)"
                        stroke-width="2"
                        stroke-opacity="0.5"
                    />
                </g>
                <rect
                    x="120"
                    y="164"
                    width="360"
                    height="196"
                    rx="8"
                    stroke="var(--border)"
                />
            {/if}
            <path d="M120 388h360" stroke="var(--border)" />
            <path
                d="M120 408h144M452 408h28"
                stroke="var(--muted-foreground)"
                stroke-width="2"
                stroke-opacity="0.5"
            />
        </g>
    </svg>
</div>

<style>
svg {
    display: block;
    width: 100%;
    height: 100%;
}

@media (prefers-reduced-motion: no-preference) {
    [data-animated="true"] .art-form {
        animation: art-arrive 3.5s var(--ease-out) both;
    }
}

@keyframes art-arrive {
    from {
        opacity: 0.4;
        transform: translateY(12px);
    }
    to {
        opacity: 1;
        transform: translateY(0);
    }
}
</style>
