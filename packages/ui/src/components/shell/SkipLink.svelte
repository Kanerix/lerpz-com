<script lang="ts">
let {
    targetId,
    label = "Skip to content",
}: { targetId: string; label?: string } = $props();

function focusContent() {
    document.getElementById(targetId)?.focus();
}
</script>

<a
    data-slot="skip-link"
    href={`#${targetId}`}
    onclick={focusContent}
    class="fixed top-3 left-5 z-[100] -translate-y-24 rounded-lg bg-foreground px-5 py-3 text-sm font-medium text-background focus:translate-y-0 focus-visible:outline-2 focus-visible:outline-offset-4 focus-visible:outline-ring"
    >{label}</a
>
