<script lang="ts">
import Icon from "@iconify/svelte";
import BrandMark from "../brand-mark/BrandMark.svelte";
import Button from "../button/Button.svelte";
import ShellHeader from "./ShellHeader.svelte";
import ShellNavigation from "./ShellNavigation.svelte";
import type { SiteHeaderProps } from "./shell-types.js";
import ThemeButton from "./ThemeButton.svelte";

let {
    name,
    homeHref,
    logoSrc,
    links,
    currentPath,
    actions: headerActions,
    mobileActions,
    navigationLabel = "Main navigation",
}: SiteHeaderProps = $props();

const hasMenu = $derived(
    links.length > 0 || Boolean(headerActions || mobileActions),
);
const id = $props.id();
let dialog = $state<HTMLDialogElement>();
let menuButton: HTMLButtonElement | undefined;
let homeLink: HTMLAnchorElement;
let mobileOpen = $state(false);

function openMenu(event: MouseEvent) {
    menuButton = event.currentTarget as HTMLButtonElement;
    dialog?.showModal();
    mobileOpen = true;
}

function closeMenu() {
    if (dialog?.open) dialog.close();
}

function restoreFocus() {
    mobileOpen = false;
    if (menuButton?.getClientRects().length) menuButton.focus();
    else homeLink?.focus();
}

function closeOnLink(event: MouseEvent) {
    if (event.target instanceof Element && event.target.closest("a[href]"))
        closeMenu();
}

function closeDesktopMenu() {
    const row = menuButton?.closest('[data-slot="shell-header"]');
    if (
        row &&
        row.getBoundingClientRect().width >=
            70 *
                Number.parseFloat(
                    getComputedStyle(document.documentElement).fontSize,
                )
    )
        closeMenu();
}

$effect(() => {
    void currentPath;
    closeMenu();
});
</script>

<svelte:window
    onhashchange={closeMenu}
    onpopstate={closeMenu}
    onresize={closeDesktopMenu}
/>

<ShellHeader>
    {#snippet leading()}
        {#if hasMenu}
            <Button
                type="button"
                variant="ghost"
                size="icon"
                data-slot="site-menu-trigger"
                class="size-11 shrink-0"
                aria-label="Open navigation menu"
                aria-expanded={mobileOpen}
                aria-controls={`${id}-navigation`}
                onclick={openMenu}
            >
                <Icon icon="fa6-solid:bars" class="size-5" aria-hidden="true" />
            </Button>
        {/if}
        <a
            bind:this={homeLink}
            href={homeHref}
            aria-label={`${name} home`}
            class="text-foreground focus-visible:outline-ring inline-flex min-h-11 max-w-full min-w-[min(7rem,100%)] flex-1 items-center rounded-lg hover:opacity-80 focus-visible:outline-2 focus-visible:outline-offset-4"
        >
            <BrandMark {name} {logoSrc} />
        </a>
    {/snippet}
    {#snippet navigation()}
        {#if links.length}
            <div class="shell-desktop-navigation hidden">
                <ShellNavigation
                    {links}
                    {currentPath}
                    label={navigationLabel}
                />
            </div>
        {/if}
    {/snippet}
    {#snippet actions()}
        {#if headerActions}
            <div class="shell-desktop-actions hidden items-center gap-2">
                {@render headerActions()}
            </div>
        {/if}
        <ThemeButton />
    {/snippet}
</ShellHeader>

{#if hasMenu}
    <!-- biome-ignore lint/a11y/useKeyWithClickEvents: delegates link clicks; Escape closes the dialog. -->
    <dialog
        bind:this={dialog}
        id={`${id}-navigation`}
        data-slot="site-mobile-navigation"
        aria-label={navigationLabel}
        onclose={restoreFocus}
        onclick={closeOnLink}
        class="bg-background text-foreground backdrop:bg-background/80 fixed inset-0 m-0 h-dvh max-h-none w-full max-w-none overflow-y-auto overscroll-contain border-0 p-0"
    >
        <div class="flex min-h-full min-w-0 flex-col">
            <div
                class="border-border flex min-h-20 items-center justify-between gap-3 border-b px-5 py-3 sm:px-8"
            >
                <span aria-hidden="true" class="min-w-0"
                    ><BrandMark {name} {logoSrc} /></span
                >
                <Button
                    type="button"
                    variant="ghost"
                    size="icon"
                    class="size-11 shrink-0"
                    aria-label="Close navigation menu"
                    onclick={closeMenu}
                    autofocus
                >
                    <Icon
                        icon="fa6-solid:xmark"
                        class="size-5"
                        aria-hidden="true"
                    />
                </Button>
            </div>
            <div class="flex min-w-0 flex-1 flex-col gap-6 px-5 py-6 sm:px-8">
                {#if links.length}
                    <ShellNavigation
                        {links}
                        {currentPath}
                        label={navigationLabel}
                        vertical
                    />
                {/if}
                {#if mobileActions || headerActions}
                    <div
                        class="border-border flex flex-col gap-2 border-t pt-6 [&_[data-slot=button]]:min-h-11"
                    >
                        {#if mobileActions}
                            {@render mobileActions()}
                        {:else}
                            {@render headerActions?.()}
                        {/if}
                    </div>
                {/if}
            </div>
        </div>
    </dialog>
{/if}

<style>
@container shell-header (min-width: 70rem) {
    .shell-desktop-navigation {
        display: block;
    }

    .shell-desktop-actions {
        display: flex;
    }

    :global([data-slot="site-menu-trigger"]) {
        display: none;
    }
}
</style>
