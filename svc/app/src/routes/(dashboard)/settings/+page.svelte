<script lang="ts">
import Icon from "@iconify/svelte";
import { Button, Input, ScrollArea } from "@lerpz/ui";
import { setMode, userPrefersMode } from "mode-watcher";
import { toast } from "svelte-sonner";
import { msalStore } from "$lib/auth/msal.svelte.js";
import UserAvatar from "$lib/components/avatar/UserAvatar.svelte";

// DRAFT: this page scaffolds the account settings surface. Preferences are held
// in local state and "Save" just shows a toast so the layout can be reviewed.
// Persisting these should call the profile/preferences API once it exists; the
// theme selector is already wired to mode-watcher and takes effect immediately.

type ThemePref = "light" | "dark" | "system";

const account = $derived(msalStore.activeAccount);

const themeOptions = [
    { value: "light", label: "Light" },
    { value: "dark", label: "Dark" },
    { value: "system", label: "System" },
];

type Toggle = {
    id: string;
    title: string;
    description: string;
    enabled: boolean;
};

let notifications = $state<Toggle[]>([
    {
        id: "product",
        title: "Product updates",
        description: "New tools, models and features as they ship.",
        enabled: true,
    },
    {
        id: "activity",
        title: "Activity digest",
        description: "A weekly summary of your generations and agents.",
        enabled: false,
    },
    {
        id: "security",
        title: "Security alerts",
        description: "Sign-ins from new devices and role changes.",
        enabled: true,
    },
]);

let saving = $state(false);

function setTheme(value: string) {
    setMode(value as ThemePref);
}

async function save(event: SubmitEvent) {
    event.preventDefault();
    if (saving) return;
    saving = true;
    try {
        // TODO: await updatePreferences({ notifications }) once the
        // preferences endpoint is available.
        await new Promise((resolve) => setTimeout(resolve, 600));
        toast.success("Settings saved");
    } catch (err) {
        toast.error("Couldn't save settings", {
            description:
                err instanceof Error ? err.message : "Please try again.",
        });
    } finally {
        saving = false;
    }
}
</script>

<ScrollArea class="h-full" orientation="vertical">
    <div class="mx-auto flex w-full max-w-2xl flex-col gap-8 px-4 py-8">
        <header class="flex items-center gap-3">
            <Icon icon="fa6-solid:gear" class="text-primary size-6" />
            <div class="flex flex-col gap-1">
                <h1 class="text-2xl font-semibold tracking-tight">Settings</h1>
                <p class="text-muted-foreground text-sm">
                    Manage your profile, appearance and notification
                    preferences.
                </p>
            </div>
        </header>

        <form class="flex flex-col gap-8" onsubmit={save}>
            <!-- Profile -->
            <section class="flex flex-col gap-4">
                <h2
                    class="text-muted-foreground text-sm font-semibold tracking-wide uppercase"
                >
                    Profile
                </h2>

                <div class="flex items-center gap-4">
                    <UserAvatar size="lg" />
                    <div class="flex min-w-0 flex-col">
                        <span class="truncate text-sm font-medium"
                            >{account?.name}</span
                        >
                        <span class="text-muted-foreground truncate text-xs"
                            >{account?.username}</span
                        >
                    </div>
                </div>

                <div class="flex flex-col gap-2">
                    <label for="email" class="text-sm font-medium">Email</label>
                    <Input
                        id="email"
                        value={account?.username ?? ""}
                        disabled
                        readonly
                    />
                    <p class="text-muted-foreground text-xs">
                        Your profile is managed by your organisation and can't
                        be changed here.
                    </p>
                </div>
            </section>

            <!-- Appearance -->
            <section class="flex flex-col gap-4">
                <div class="flex flex-col gap-1">
                    <h2
                        class="text-muted-foreground text-sm font-semibold tracking-wide uppercase"
                    >
                        Appearance
                    </h2>
                    <p class="text-muted-foreground text-xs">
                        Choose how Lerpz looks. System follows your device
                        setting.
                    </p>
                </div>

                <div class="flex flex-col gap-2">
                    <label for="theme-preference" class="text-sm font-medium"
                        >Theme</label
                    >
                    <select
                        id="theme-preference"
                        name="theme"
                        value={$userPrefersMode}
                        onchange={(event) =>
                            setTheme(event.currentTarget.value)}
                        class="border-input bg-input/30 focus-visible:outline-ring min-h-11 w-full rounded-lg border px-3 py-2 text-sm focus-visible:outline-2 sm:w-60"
                    >
                        {#each themeOptions as option (option.value)}
                            <option value={option.value}>{option.label}</option>
                        {/each}
                    </select>
                </div>
            </section>

            <!-- Notifications -->
            <section class="flex flex-col gap-4">
                <h2
                    class="text-muted-foreground text-sm font-semibold tracking-wide uppercase"
                >
                    Notifications
                </h2>

                <div class="flex flex-col divide-y rounded-xl border">
                    {#each notifications as item (item.id)}
                        <div class="flex items-start justify-between gap-4 p-4">
                            <span class="flex flex-col gap-0.5">
                                <label
                                    id={`notification-${item.id}-label`}
                                    for={`notification-${item.id}`}
                                    class="flex min-h-11 cursor-pointer items-center text-sm font-medium"
                                    >{item.title}</label
                                >
                                <span
                                    id={`notification-${item.id}-description`}
                                    class="text-muted-foreground text-xs"
                                    >{item.description}</span
                                >
                            </span>
                            <button
                                id={`notification-${item.id}`}
                                type="button"
                                role="switch"
                                aria-labelledby={`notification-${item.id}-label`}
                                aria-describedby={`notification-${item.id}-description`}
                                aria-checked={item.enabled}
                                onclick={() => (item.enabled = !item.enabled)}
                                class="relative mt-0.5 inline-flex h-6 w-11 shrink-0 items-center rounded-full transition-colors focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ring pointer-coarse:before:absolute pointer-coarse:before:-inset-y-2.5 pointer-coarse:before:inset-x-0
                {item.enabled ? "bg-primary" : "bg-input"}"
                            >
                                <span
                                    class="inline-block size-5 translate-x-0.5 rounded-full bg-background shadow transition-transform
                  {item.enabled ? "translate-x-[22px]" : ""}"
                                ></span>
                            </button>
                        </div>
                    {/each}
                </div>
            </section>

            <!-- Danger zone -->
            <section class="flex flex-col gap-4">
                <h2
                    class="text-muted-foreground text-sm font-semibold tracking-wide uppercase"
                >
                    Account
                </h2>
                <div
                    class="border-destructive/40 flex flex-col gap-3 rounded-xl border p-4 sm:flex-row sm:items-center sm:justify-between"
                >
                    <div class="flex flex-col gap-0.5">
                        <span class="text-sm font-medium">Sign out</span>
                        <span class="text-muted-foreground text-xs">
                            End your session on this device.
                        </span>
                    </div>
                    <Button
                        type="button"
                        variant="outline"
                        class="text-destructive hover:text-destructive"
                        onclick={() => msalStore.logoutRedirect()}
                    >
                        <Icon
                            icon="fa6-solid:right-from-bracket"
                            class="size-4"
                        />
                        Sign out
                    </Button>
                </div>
            </section>

            <div class="flex items-center justify-end gap-3 border-t pt-6">
                <Button type="submit" disabled={saving}>
                    {#if saving}
                        <Icon
                            icon="fa6-solid:spinner"
                            class="size-4 animate-spin"
                        />
                        Saving…
                    {:else}
                        <Icon icon="fa6-solid:check" class="size-4" />
                        Save changes
                    {/if}
                </Button>
            </div>
        </form>
    </div>
</ScrollArea>
