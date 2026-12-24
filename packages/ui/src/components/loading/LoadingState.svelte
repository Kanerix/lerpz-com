<script lang="ts">
let {
    label,
    description,
    brandName = "Lerpz",
}: {
    label: string;
    description: string;
    brandName?: string;
} = $props();
</script>

<div
    class="bg-background flex min-h-svh items-center justify-center px-6"
    role="status"
    aria-live="polite"
>
    <div class="enter flex flex-col items-center gap-7 text-center">
        <div
            class="loading-mark relative flex size-20 items-center justify-center"
        >
            <div
                aria-hidden="true"
                class="loading-ring border-border border-t-primary absolute inset-0 rounded-full border"
            ></div>
            <img src="/lerpz.svg" alt={brandName} class="size-10">
        </div>
        <div class="flex flex-col gap-2">
            <p class="text-base font-semibold tracking-tight">{label}</p>
            <p class="text-muted-foreground text-sm">{description}</p>
        </div>
        <div
            aria-hidden="true"
            class="bg-muted h-1 w-24 overflow-hidden rounded-full"
        >
            <div
                class="loading-progress bg-primary/60 h-full w-1/2 rounded-full"
            ></div>
        </div>
    </div>
</div>

<style>
.loading-ring {
    animation: orbit 1.8s linear infinite;
}

.loading-progress {
    animation: progress 1.8s ease-in-out infinite alternate;
}

@keyframes orbit {
    to {
        transform: rotate(360deg);
    }
}

@keyframes progress {
    from {
        transform: translateX(-70%);
    }
    to {
        transform: translateX(170%);
    }
}

@media (prefers-reduced-motion: reduce) {
    .loading-ring,
    .loading-progress {
        animation: none;
    }
}
</style>
