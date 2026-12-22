<script module lang="ts">
export type ProductScene =
    | "workspace"
    | "gateway"
    | "model-network"
    | "signal-exchange"
    | "chat-thinking"
    | "image-composition"
    | "image-processing"
    | "video-keyframes";
</script>

<script lang="ts">
import { cn } from "../../lib/utils.js";

let { scene, class: className }: { scene: ProductScene; class?: string } =
    $props();
const id = $props.id();
</script>

<svg
    xmlns="http://www.w3.org/2000/svg"
    viewBox="0 0 600 400"
    fill="none"
    aria-hidden="true"
    focusable="false"
    class={cn("pointer-events-none block", className)}
>
    <defs>
        <clipPath id={`${id}-canvas`}>
            <rect x="154" y="100" width="242" height="138" rx="8" />
        </clipPath>
    </defs>

    <g stroke-linecap="round" stroke-linejoin="round">
        {#if scene === "workspace"}
            <rect
                x="88"
                y="72"
                width="424"
                height="196"
                rx="12"
                fill="var(--card)"
                stroke="var(--border)"
            />
            <path d="M88 108H512" stroke="var(--border)" />
            <rect
                x="108"
                y="85"
                width="84"
                height="10"
                rx="5"
                fill="var(--secondary)"
            />
            <path
                d="M210 90H254M466 90H490"
                stroke="var(--muted-foreground)"
                stroke-width="2"
            />
            <path
                d="M112 130H282Q290 130 290 138V178Q290 186 282 186H150L134 200V186H112Q104 186 104 178V138Q104 130 112 130Z"
                fill="var(--muted)"
                stroke="var(--border)"
            />
            <path
                d="M124 150H222M124 166H260"
                stroke="var(--muted-foreground)"
                stroke-width="2.5"
            />
            <path
                d="M186 198H282Q290 198 290 206V234Q290 242 282 242H266V254L250 242H186Q178 242 178 234V206Q178 198 186 198Z"
                fill="var(--secondary)"
                stroke="var(--border)"
            />
            <path
                d="M196 220H258"
                stroke="var(--muted-foreground)"
                stroke-width="2.5"
            />
            <rect
                x="310"
                y="124"
                width="94"
                height="122"
                rx="8"
                fill="var(--muted)"
                stroke="var(--border)"
            />
            <rect
                x="320"
                y="134"
                width="74"
                height="72"
                rx="8"
                fill="var(--secondary)"
            />
            <circle cx="376" cy="152" r="9" fill="var(--chart-3)" />
            <path
                d="M324 198L346 164L366 184L376 174L390 198Z"
                fill="var(--chart-2)"
                fill-opacity=".4"
            />
            <path
                d="M326 222H384M326 234H362"
                stroke="var(--muted-foreground)"
                stroke-width="2"
            />
            <path
                d="M430 128H478L492 142V242Q492 250 484 250H430Q422 250 422 242V136Q422 128 430 128Z"
                fill="var(--muted)"
                stroke="var(--border)"
            />
            <path
                d="M478 128V142H492M438 198H478M438 214H470M438 230H460"
                stroke="var(--muted-foreground)"
                stroke-width="2"
            />
            <path d="M443 128V174L456 166L469 174V128" fill="var(--primary)" />
        {:else if scene === "gateway"}
            <rect
                x="132"
                y="76"
                width="248"
                height="190"
                rx="12"
                fill="var(--card)"
                stroke="var(--border)"
            />
            <path d="M132 116H380" stroke="var(--border)" />
            <text x="154" y="103" fill="var(--muted-foreground)" font-size="20">
                Work account
            </text>
            <circle
                cx="176"
                cy="150"
                r="14"
                fill="var(--secondary)"
                stroke="var(--border)"
            />
            <circle cx="176" cy="146" r="5" fill="var(--muted-foreground)" />
            <path d="M166 159Q176 144 186 159" fill="var(--muted-foreground)" />
            <path
                d="M204 144H348M204 158H302"
                stroke="var(--muted-foreground)"
                stroke-width="2.5"
            />
            <rect
                x="154"
                y="180"
                width="202"
                height="36"
                rx="8"
                fill="var(--muted)"
                stroke="var(--border)"
            />
            <path
                d="M170 198H318"
                stroke="var(--muted-foreground)"
                stroke-width="2"
            />
            <path
                d="M154 238H254M154 250H222"
                stroke="var(--muted-foreground)"
                stroke-width="2"
            />
            <rect
                x="340"
                y="148"
                width="134"
                height="112"
                rx="12"
                fill="var(--secondary)"
                stroke="var(--border)"
            />
            <path
                d="M407 168L438 180V204Q438 228 407 242Q376 228 376 204V180Z"
                fill="var(--card)"
                stroke="var(--muted-foreground)"
                stroke-width="2"
            />
            <path
                d="M393 203L403 213L422 191"
                stroke="var(--chart-2)"
                stroke-width="3"
            />
        {:else if scene === "model-network"}
            <path
                d="M164 150V178H436V150M300 178V200"
                stroke="var(--muted-foreground)"
                stroke-width="2"
            />
            <rect
                x="104"
                y="72"
                width="120"
                height="80"
                rx="10"
                fill="var(--card)"
                stroke="var(--border)"
            />
            <rect
                x="240"
                y="72"
                width="120"
                height="80"
                rx="10"
                fill="var(--card)"
                stroke="var(--primary)"
                stroke-width="2"
            />
            <rect
                x="376"
                y="72"
                width="120"
                height="80"
                rx="10"
                fill="var(--card)"
                stroke="var(--border)"
            />
            <g fill="var(--secondary)" stroke="var(--border)">
                <rect x="118" y="86" width="34" height="34" rx="8" />
                <rect x="254" y="86" width="34" height="34" rx="8" />
                <rect x="390" y="86" width="34" height="34" rx="8" />
            </g>
            <g stroke="var(--muted-foreground)" stroke-width="2.5">
                <path
                    d="M162 96H202M162 110H188M122 136H184M298 96H338M298 110H324M258 136H320M434 96H474M434 110H460M394 136H456"
                />
                <path
                    d="M125 96H145V108H135L130 113V108H125ZM261 109L267 99L274 106L279 101L282 109M398 93H410L416 99V113H398ZM410 93V99H416M402 104H412M402 108H409"
                />
            </g>
            <circle cx="344" cy="82" r="10" fill="var(--primary)" />
            <path
                d="M339 82L343 86L349 79"
                stroke="var(--primary-foreground)"
                stroke-width="2"
            />
            <rect
                x="170"
                y="200"
                width="260"
                height="68"
                rx="10"
                fill="var(--muted)"
                stroke="var(--border)"
            />
            <text x="186" y="222" fill="var(--muted-foreground)" font-size="20">
                Workspace
            </text>
            <path
                d="M194 239H274V252H194ZM290 239H328V252H290ZM344 239H406V252H344Z"
                fill="var(--secondary)"
                stroke="var(--border)"
            />
        {:else if scene === "signal-exchange"}
            <rect
                x="96"
                y="88"
                width="178"
                height="148"
                rx="12"
                fill="var(--card)"
                stroke="var(--border)"
            />
            <circle cx="136" cy="124" r="18" fill="var(--secondary)" />
            <circle cx="136" cy="118" r="6" fill="var(--muted-foreground)" />
            <path d="M123 136Q136 116 149 136" fill="var(--muted-foreground)" />
            <path
                d="M166 118H248M166 132H224"
                stroke="var(--muted-foreground)"
                stroke-width="2.5"
            />
            <rect
                x="118"
                y="156"
                width="134"
                height="60"
                rx="8"
                fill="var(--muted)"
                stroke="var(--border)"
            />
            <path
                d="M120 160L185 194L250 160M120 212L158 180M250 212L212 180"
                stroke="var(--muted-foreground)"
                stroke-width="2"
            />
            <path
                d="M282 126H322L312 116M322 126L312 136M322 222H282L292 212M282 222L292 232"
                stroke="var(--chart-2)"
                stroke-width="3"
            />
            <rect
                x="330"
                y="108"
                width="174"
                height="154"
                rx="12"
                fill="var(--card)"
                stroke="var(--border)"
            />
            <circle cx="364" cy="136" r="12" fill="var(--secondary)" />
            <path
                d="M388 132H480M388 146H454"
                stroke="var(--muted-foreground)"
                stroke-width="2"
            />
            <path
                d="M356 164H478Q486 164 486 172V210Q486 218 478 218H384L368 234V218H356Q348 218 348 210V172Q348 164 356 164Z"
                fill="var(--muted)"
                stroke="var(--border)"
            />
            <path
                d="M366 182H466M366 198H438"
                stroke="var(--muted-foreground)"
                stroke-width="2.5"
            />
        {:else if scene === "chat-thinking"}
            <path
                d="M108 80H372Q384 80 384 92V168Q384 180 372 180H162L134 206V180H108Q96 180 96 168V92Q96 80 108 80Z"
                fill="var(--muted)"
                stroke="var(--border)"
            />
            <path
                d="M124 110H302M124 130H350M124 150H248"
                stroke="var(--muted-foreground)"
                stroke-width="3"
            />
            <path
                d="M254 168H492Q504 168 504 180V236Q504 248 492 248H468V270L440 248H254Q242 248 242 236V180Q242 168 254 168Z"
                fill="var(--card)"
                stroke="var(--border)"
            />
            <path
                d="M270 190H430"
                stroke="var(--muted-foreground)"
                stroke-width="2.5"
            />
            <g fill="var(--chart-2)">
                <circle cx="284" cy="220" r="7" />
                <circle cx="310" cy="220" r="7" fill-opacity=".65" />
                <circle cx="336" cy="220" r="7" fill-opacity=".35" />
            </g>
        {:else if scene === "image-composition"}
            <rect
                x="130"
                y="76"
                width="290"
                height="184"
                rx="12"
                fill="var(--card)"
                stroke="var(--border)"
            />
            <g clip-path={`url(#${id}-canvas)`}>
                <rect
                    x="154"
                    y="100"
                    width="242"
                    height="138"
                    fill="var(--muted)"
                />
                <circle cx="348" cy="134" r="18" fill="var(--chart-3)" />
                <path
                    d="M154 238L232 134L292 206L328 166L396 238Z"
                    fill="var(--chart-2)"
                    fill-opacity=".4"
                />
                <path
                    d="M154 238L232 174L284 238Z"
                    fill="var(--chart-2)"
                    fill-opacity=".5"
                />
            </g>
            <rect
                x="154"
                y="100"
                width="242"
                height="138"
                rx="8"
                stroke="var(--border)"
            />
            <path
                d="M176 128V116H192M358 116H374V128M176 210V222H192M358 222H374V210"
                stroke="var(--muted-foreground)"
                stroke-width="2.5"
            />
            <path
                d="M242 116V222M308 116V222M176 152H374M176 186H374"
                stroke="var(--muted-foreground)"
                stroke-opacity=".25"
                stroke-width="2"
            />
            <rect
                x="436"
                y="116"
                width="48"
                height="128"
                rx="8"
                fill="var(--card)"
                stroke="var(--border)"
            />
            <rect
                x="448"
                y="128"
                width="24"
                height="26"
                rx="8"
                fill="var(--chart-2)"
                fill-opacity=".65"
            />
            <rect
                x="448"
                y="166"
                width="24"
                height="26"
                rx="8"
                fill="var(--chart-3)"
                fill-opacity=".65"
            />
            <rect
                x="448"
                y="204"
                width="24"
                height="26"
                rx="8"
                fill="var(--secondary)"
                stroke="var(--border)"
            />
        {:else if scene === "image-processing"}
            <rect
                x="80"
                y="102"
                width="122"
                height="142"
                rx="10"
                fill="var(--card)"
                stroke="var(--border)"
            />
            <rect
                x="92"
                y="116"
                width="98"
                height="100"
                rx="8"
                fill="var(--muted)"
            />
            <circle
                cx="168"
                cy="138"
                r="10"
                fill="var(--chart-3)"
                fill-opacity=".6"
            />
            <path
                d="M98 204L126 158L150 188L164 174L184 204Z"
                fill="var(--muted-foreground)"
                fill-opacity=".35"
            />
            <path
                d="M96 230H164"
                stroke="var(--muted-foreground)"
                stroke-width="2"
            />
            <path
                d="M210 170H232L224 162M232 170L224 178M368 170H390L382 162M390 170L382 178"
                stroke="var(--muted-foreground)"
                stroke-width="2.5"
            />
            <rect
                x="240"
                y="82"
                width="120"
                height="176"
                rx="10"
                fill="var(--secondary)"
                stroke="var(--border)"
            />
            <g fill="var(--card)" stroke="var(--border)">
                <rect x="252" y="98" width="96" height="36" rx="8" />
                <rect x="252" y="146" width="96" height="36" rx="8" />
                <rect x="252" y="194" width="96" height="36" rx="8" />
            </g>
            <path
                d="M264 115L270 121L280 110M290 116H334M264 164H334M264 212H318"
                stroke="var(--muted-foreground)"
                stroke-width="2.5"
            />
            <rect
                x="264"
                y="161"
                width="46"
                height="6"
                rx="3"
                fill="var(--chart-2)"
            />
            <rect
                x="398"
                y="102"
                width="122"
                height="142"
                rx="10"
                fill="var(--card)"
                stroke="var(--border)"
            />
            <rect
                x="410"
                y="116"
                width="98"
                height="100"
                rx="8"
                fill="var(--muted)"
            />
            <circle cx="486" cy="138" r="10" fill="var(--chart-3)" />
            <path
                d="M416 204L444 158L468 188L482 174L502 204Z"
                fill="var(--chart-2)"
                fill-opacity=".5"
            />
            <path
                d="M414 230H482"
                stroke="var(--muted-foreground)"
                stroke-width="2"
            />
        {:else if scene === "video-keyframes"}
            <rect
                x="88"
                y="76"
                width="424"
                height="158"
                rx="12"
                fill="var(--card)"
                stroke="var(--border)"
            />
            <path d="M88 100H512M88 210H512" stroke="var(--border)" />
            <g fill="var(--secondary)">
                {#each [108, 164, 220, 276, 332, 388, 444, 484] as x (x)}
                    <rect {x} y="84" width="12" height="8" rx="2" />
                    <rect {x} y="218" width="12" height="8" rx="2" />
                {/each}
            </g>
            <g fill="var(--muted)" stroke="var(--border)">
                <rect x="106" y="112" width="116" height="86" rx="8" />
                <rect x="242" y="112" width="116" height="86" rx="8" />
                <rect x="378" y="112" width="116" height="86" rx="8" />
            </g>
            <g fill="var(--chart-2)" fill-opacity=".35">
                <path d="M114 190L144 144L172 176L188 158L214 190Z" />
                <path d="M250 190L280 144L308 176L324 158L350 190Z" />
                <path d="M386 190L416 144L444 176L460 158L486 190Z" />
            </g>
            <circle
                cx="300"
                cy="155"
                r="27"
                fill="var(--card)"
                stroke="var(--border)"
            />
            <path d="M292 139L316 155L292 171Z" fill="var(--primary)" />
            <path
                d="M106 256H494M164 244V268M436 244V268"
                stroke="var(--muted-foreground)"
                stroke-width="2"
            />
            <g
                fill="var(--secondary)"
                stroke="var(--muted-foreground)"
                stroke-width="2"
            >
                <path d="M164 248L172 256L164 264L156 256Z" />
                <path d="M436 248L444 256L436 264L428 256Z" />
            </g>
            <path
                d="M300 238V270M292 238H308L300 246Z"
                fill="var(--chart-3)"
                stroke="var(--chart-3)"
                stroke-width="2"
            />
        {/if}
    </g>
</svg>
