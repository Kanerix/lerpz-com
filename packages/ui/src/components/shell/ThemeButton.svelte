<script lang="ts">
import Icon from "@iconify/svelte";
import { mode, toggleMode } from "mode-watcher";
import Button from "../button/Button.svelte";
</script>

<Button
    data-slot="theme-toggle"
    type="button"
    variant="ghost"
    size="icon"
    class="size-11"
    onclick={toggleMode}
    aria-label={$mode === "dark"
        ? "Switch to light theme"
        : "Switch to dark theme"}
    title={$mode === "dark" ? "Switch to light theme" : "Switch to dark theme"}
>
    <Icon
        icon={$mode === "dark" ? "fa6-solid:sun" : "fa6-solid:moon"}
        class="size-5"
        aria-hidden="true"
    />
</Button>
