<script lang="ts">
import { cn } from "../../lib/utils.js";

let {
    scene,
    class: className,
}: {
    scene:
        | "software-workbench"
        | "conversation"
        | "image"
        | "agent"
        | "workshop"
        | "structure"
        | "contact";
    class?: string;
} = $props();
</script>

<svg
    viewBox="0 0 600 500"
    fill="none"
    xmlns="http://www.w3.org/2000/svg"
    aria-hidden="true"
    focusable="false"
    stroke-linecap="round"
    stroke-linejoin="round"
    font-family="inherit"
    font-size="22"
    class={cn("company-artwork block aspect-[4/3] w-full", className)}
>
    {#if scene === "software-workbench"}
        <g transform="rotate(-6 265 199)">
            <rect
                x="108"
                y="98"
                width="314"
                height="202"
                rx="10"
                fill="var(--muted)"
                stroke="var(--border)"
            />
        </g>
        <path
            d="M428 166h10"
            stroke="var(--muted-foreground)"
            stroke-width="2"
        />
        <rect
            x="438"
            y="88"
            width="64"
            height="82"
            rx="8"
            fill="var(--secondary)"
            stroke="var(--border)"
        />
        <path
            d="M452 102h35v19h-16l-9 8v-8h-10Z"
            stroke="var(--muted-foreground)"
            stroke-width="2"
        />
        <text x="456" y="156" fill="var(--muted-foreground)">AI</text>
        <rect
            x="100"
            y="106"
            width="328"
            height="196"
            rx="10"
            fill="var(--card)"
            stroke="var(--border)"
        />
        <path d="M100 142h328" stroke="var(--border)" />
        <circle cx="118" cy="124" r="3" fill="var(--muted-foreground)" />
        <circle cx="132" cy="124" r="3" fill="var(--muted-foreground)" />
        <rect
            x="154"
            y="117"
            width="174"
            height="14"
            rx="4"
            fill="var(--muted)"
        />
        <rect
            x="116"
            y="157"
            width="48"
            height="128"
            rx="8"
            fill="var(--muted)"
        />
        <path
            d="M129 176h22m-22 21h16m-16 21h22m-22 21h16"
            stroke="var(--muted-foreground)"
            stroke-width="2"
        />
        <text x="184" y="176" fill="var(--muted-foreground)">Code</text>
        <path
            d="M182 185h46"
            stroke="var(--muted-foreground)"
            stroke-width="2"
        />
        <path
            d="m197 209-12 10 12 10m48-20 12 10-12 10m-20-17-8 20M185 252h92m-76 16h60"
            stroke="var(--muted-foreground)"
            stroke-width="3"
        />
        <rect
            x="310"
            y="184"
            width="184"
            height="130"
            rx="10"
            fill="var(--card)"
            stroke="var(--border)"
        />
        <text x="326" y="213" fill="var(--muted-foreground)">Preview</text>
        <path d="M310 225h184" stroke="var(--border)" />
        <rect
            x="326"
            y="239"
            width="46"
            height="58"
            rx="8"
            fill="var(--secondary)"
        />
        <path
            d="m337 279 12-17 12 17"
            stroke="var(--chart-2)"
            stroke-width="3"
        />
        <path
            d="M386 245h89m-89 15h62"
            stroke="var(--muted-foreground)"
            stroke-width="2"
        />
        <rect
            x="386"
            y="281"
            width="52"
            height="14"
            rx="4"
            fill="var(--primary)"
        />
    {:else if scene === "conversation"}
        <rect
            x="108"
            y="90"
            width="366"
            height="222"
            rx="10"
            fill="var(--muted)"
            stroke="var(--border)"
        />
        <path
            d="M126 114h56m12 0h28"
            stroke="var(--muted-foreground)"
            stroke-width="2"
        />
        <path
            d="M140 130h222a10 10 0 0 1 10 10v66a10 10 0 0 1-10 10H176l-28 22v-22h-8a10 10 0 0 1-10-10v-66a10 10 0 0 1 10-10Z"
            fill="var(--card)"
            stroke="var(--border)"
        />
        <text x="150" y="160" fill="var(--muted-foreground)">Question</text>
        <path
            d="M150 182h166m-166 15h112"
            stroke="var(--muted-foreground)"
            stroke-width="2"
        />
        <path
            d="M252 224h228a10 10 0 0 1 10 10v62a10 10 0 0 1-10 10h-8v14l-24-14H252a10 10 0 0 1-10-10v-62a10 10 0 0 1 10-10Z"
            fill="var(--card)"
            stroke="var(--border)"
        />
        <path d="m263 245 6 6 11-12" stroke="var(--chart-2)" stroke-width="3" />
        <text x="292" y="255" fill="var(--muted-foreground)">Reply</text>
        <path
            d="M264 276h204m-204 15h144"
            stroke="var(--muted-foreground)"
            stroke-width="2"
        />
    {:else if scene === "image"}
        <g transform="rotate(7 198 217)">
            <rect
                x="98"
                y="164"
                width="196"
                height="106"
                rx="10"
                fill="var(--muted)"
                stroke="var(--border)"
            />
            <text x="116" y="196" fill="var(--muted-foreground)">Prompt</text>
            <path
                d="M116 215h152m-152 16h112m-112 16h132"
                stroke="var(--muted-foreground)"
                stroke-width="2"
            />
        </g>
        <path
            d="m313 281-16 35m141-35 16 35M288 281h174"
            stroke="var(--muted-foreground)"
            stroke-width="3"
        />
        <rect
            x="252"
            y="88"
            width="232"
            height="194"
            rx="10"
            fill="var(--card)"
            stroke="var(--border)"
        />
        <rect
            x="268"
            y="104"
            width="200"
            height="140"
            rx="8"
            fill="var(--secondary)"
            stroke="var(--border)"
        />
        <circle cx="419" cy="132" r="14" fill="var(--chart-3)" />
        <path
            d="m268 216 57-64 61 64 33-34 49 44v10a8 8 0 0 1-8 8H276a8 8 0 0 1-8-8Z"
            fill="var(--muted)"
        />
        <path
            d="m285 215 40-45 44 45m23 0 27-28 33 35"
            stroke="var(--chart-2)"
            stroke-width="3"
        />
        <path
            d="M272 263h92m64 0h36"
            stroke="var(--muted-foreground)"
            stroke-width="2"
        />
        <path
            d="M200 290v12h78v-20m-6 8 6-8 6 8"
            stroke="var(--muted-foreground)"
            stroke-width="2"
        />
    {:else if scene === "agent"}
        <g stroke="var(--muted-foreground)" stroke-width="2">
            <path
                d="M322 130h100q6 0 6 6v12M428 300v20q0 6-6 6H216q-6 0-6-6v-10"
            />
            <path d="m422 142 6 6 6-6M204 316l6-6 6 6" />
        </g>
        <rect
            x="100"
            y="88"
            width="222"
            height="216"
            rx="10"
            fill="var(--card)"
            stroke="var(--border)"
        />
        <text x="122" y="122" fill="var(--muted-foreground)">Tasks</text>
        <path d="M100 138h222" stroke="var(--border)" />
        <rect
            x="122"
            y="158"
            width="22"
            height="22"
            rx="4"
            fill="var(--secondary)"
            stroke="var(--border)"
        />
        <rect
            x="122"
            y="204"
            width="22"
            height="22"
            rx="4"
            fill="var(--secondary)"
            stroke="var(--border)"
        />
        <rect
            x="122"
            y="250"
            width="22"
            height="22"
            rx="4"
            stroke="var(--muted-foreground)"
            stroke-width="2"
        />
        <path
            d="m127 168 5 5 8-10m-13 51 5 5 8-10"
            stroke="var(--chart-2)"
            stroke-width="3"
        />
        <path
            d="M162 164h136m-136 15h96m-96 31h118m-118 15h80m-80 31h130m-130 15h92"
            stroke="var(--muted-foreground)"
            stroke-width="2"
        />
        <rect
            x="354"
            y="154"
            width="152"
            height="146"
            rx="10"
            fill="var(--muted)"
            stroke="var(--border)"
        />
        <text x="370" y="186" fill="var(--muted-foreground)">Memory</text>
        <path d="M370 204h120" stroke="var(--border)" />
        <rect
            x="370"
            y="220"
            width="120"
            height="30"
            rx="8"
            fill="var(--card)"
            stroke="var(--border)"
        />
        <circle cx="384" cy="235" r="4" fill="var(--primary)" />
        <path
            d="M398 235h76m-104 32h110m-110 14h72"
            stroke="var(--muted-foreground)"
            stroke-width="2"
        />
    {:else if scene === "workshop"}
        <path
            d="M106 296h392m-370 0v22m348-22v22"
            stroke="var(--muted-foreground)"
            stroke-width="3"
        />
        <rect
            x="184"
            y="90"
            width="236"
            height="166"
            rx="10"
            fill="var(--card)"
            stroke="var(--border)"
        />
        <path d="M184 124h236" stroke="var(--border)" />
        <text x="202" y="115" fill="var(--muted-foreground)">Editor</text>
        <rect
            x="200"
            y="140"
            width="204"
            height="100"
            rx="8"
            fill="var(--muted)"
        />
        <path
            d="m224 157-12 10 12 10m44-20 12 10-12 10m-20-19-8 20M216 200h106m-90 16h120"
            stroke="var(--muted-foreground)"
            stroke-width="3"
        />
        <path
            d="M302 256v23m-28 0h56"
            stroke="var(--muted-foreground)"
            stroke-width="3"
        />
        <rect
            x="232"
            y="287"
            width="140"
            height="9"
            rx="4"
            fill="var(--secondary)"
            stroke="var(--border)"
        />
        <g transform="rotate(-7 148 204)">
            <rect
                x="94"
                y="146"
                width="108"
                height="116"
                rx="10"
                fill="var(--muted)"
                stroke="var(--border)"
            />
            <path
                d="M110 177v-13h25l7 7h44v29h-76Z"
                fill="var(--card)"
                stroke="var(--muted-foreground)"
                stroke-width="2"
            />
            <path
                d="M110 220h70m-70 17h48"
                stroke="var(--muted-foreground)"
                stroke-width="2"
            />
            <circle cx="178" cy="246" r="4" fill="var(--chart-3)" />
        </g>
        <path
            d="M152 138v-16h26m-8-6 8 6-8 6M420 160h52v16"
            stroke="var(--muted-foreground)"
            stroke-width="2"
        />
        <rect
            x="438"
            y="182"
            width="68"
            height="94"
            rx="10"
            fill="var(--secondary)"
            stroke="var(--border)"
        />
        <path
            d="m454 202 8 8-8 8m16 0h19M452 240h40m-40 17h28"
            stroke="var(--muted-foreground)"
            stroke-width="2"
        />
        <circle cx="492" cy="193" r="3" fill="var(--chart-2)" />
    {:else if scene === "structure"}
        <path
            d="M172 113h-44v172h44M128 199h44M300 144v24m-6-8 6 8 6-8M300 230v24m-6-8 6 8 6-8"
            stroke="var(--muted-foreground)"
            stroke-width="2"
        />
        <rect
            x="180"
            y="82"
            width="240"
            height="62"
            rx="10"
            fill="var(--card)"
            stroke="var(--border)"
        />
        <rect
            x="200"
            y="98"
            width="34"
            height="30"
            rx="4"
            fill="var(--muted)"
            stroke="var(--muted-foreground)"
            stroke-width="2"
        />
        <path
            d="M200 108h34"
            stroke="var(--muted-foreground)"
            stroke-width="2"
        />
        <text x="254" y="121" fill="var(--muted-foreground)">App</text>
        <rect
            x="390"
            y="106"
            width="12"
            height="12"
            rx="3"
            fill="var(--primary)"
        />
        <rect
            x="180"
            y="168"
            width="240"
            height="62"
            rx="10"
            fill="var(--muted)"
            stroke="var(--border)"
        />
        <path
            d="m210 188-10 11 10 11m14-22 10 11-10 11"
            stroke="var(--muted-foreground)"
            stroke-width="3"
        />
        <text x="254" y="207" fill="var(--muted-foreground)">API</text>
        <circle cx="396" cy="199" r="5" fill="var(--chart-2)" />
        <rect
            x="180"
            y="254"
            width="240"
            height="62"
            rx="10"
            fill="var(--card)"
            stroke="var(--border)"
        />
        <rect
            x="200"
            y="272"
            width="12"
            height="12"
            rx="3"
            stroke="var(--muted-foreground)"
            stroke-width="2"
        />
        <rect
            x="222"
            y="287"
            width="12"
            height="12"
            rx="3"
            stroke="var(--muted-foreground)"
            stroke-width="2"
        />
        <path
            d="M212 278h16v9"
            stroke="var(--muted-foreground)"
            stroke-width="2"
        />
        <text x="254" y="293" fill="var(--muted-foreground)">Agents</text>
        <circle cx="396" cy="285" r="5" fill="var(--chart-3)" />
        <path d="M438 82h20v234h-20" stroke="var(--border)" />
    {:else if scene === "contact"}
        <path
            d="M110 156 210 100l100 56v110H110Z"
            fill="var(--muted)"
            stroke="var(--border)"
        />
        <rect
            x="132"
            y="88"
            width="156"
            height="132"
            rx="8"
            fill="var(--card)"
            stroke="var(--border)"
        />
        <text x="150" y="122" fill="var(--muted-foreground)">Message</text>
        <path
            d="M150 144h120m-120 17h88m-88 17h106"
            stroke="var(--muted-foreground)"
            stroke-width="2"
        />
        <path
            d="m110 156 100 66 100-66v110a10 10 0 0 1-10 10H120a10 10 0 0 1-10-10Z"
            fill="var(--card)"
            stroke="var(--border)"
        />
        <path
            d="m110 266 73-62m127 62-73-62"
            stroke="var(--muted-foreground)"
            stroke-width="2"
        />
        <path
            d="M310 232h30v30h28m-8-6 8 6-8 6"
            stroke="var(--muted-foreground)"
            stroke-width="2"
        />
        <rect
            x="374"
            y="194"
            width="130"
            height="118"
            rx="10"
            fill="var(--muted)"
            stroke="var(--border)"
        />
        <text x="390" y="224" fill="var(--muted-foreground)">Inbox</text>
        <rect
            x="390"
            y="242"
            width="98"
            height="26"
            rx="6"
            fill="var(--card)"
            stroke="var(--border)"
        />
        <circle cx="403" cy="255" r="4" fill="var(--primary)" />
        <path
            d="M417 255h56m-83 30h92m-92 13h58"
            stroke="var(--muted-foreground)"
            stroke-width="2"
        />
    {/if}
</svg>

<style>
.company-artwork {
    pointer-events: none;
}
</style>
