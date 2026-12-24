<script lang="ts">
import { notifyPromptEnhanced } from "$lib/ai/enhance.js";
import EnhanceButton from "./EnhanceButton.svelte";

let {
    prompt,
    onChange,
    enhance,
    isPending,
    isEnhancePending,
}: {
    prompt: string;
    onChange: (prompt: string) => void;
    enhance?: (prompt: string) => Promise<string>;
    isPending: boolean;
    isEnhancePending: boolean;
} = $props();

async function handleEnhance() {
    const original = prompt;
    if (!original.trim() || !enhance) return;
    const enhanced = await enhance(original);
    if (enhanced === original) return;
    onChange(enhanced);
    notifyPromptEnhanced(() => onChange(original));
}
</script>

<EnhanceButton
    class="size-9 rounded-lg text-muted-foreground pointer-coarse:size-11"
    loading={isEnhancePending}
    disabled={isPending || !prompt.trim() || !enhance}
    onclick={handleEnhance}
/>
