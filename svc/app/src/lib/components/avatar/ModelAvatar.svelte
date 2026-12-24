<script lang="ts">
import Icon from "@iconify/svelte";
import { Avatar, AvatarFallback } from "@lerpz/ui";
import { cn } from "@lerpz/ui/lib/utils";
import { modelProviderIcon } from "$lib/ai/model-provider.js";

let {
    provider = null,
    label,
    size = "sm",
    class: className,
}: {
    provider?: string | null;
    label?: string;
    size?: "sm" | "default" | "lg";
    class?: string;
} = $props();
</script>

<Avatar {size} class={cn("shrink-0 rounded-none", className)}>
    <AvatarFallback class="text-foreground bg-transparent">
        <Icon
            icon={modelProviderIcon(provider)}
            class="size-full p-1"
            aria-label={label ?? "AI"}
            aria-hidden="false"
        />
    </AvatarFallback>
</Avatar>
