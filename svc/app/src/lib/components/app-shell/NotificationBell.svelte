<script lang="ts">
import Icon from "@iconify/svelte";
import {
    buttonVariants,
    Popover,
    PopoverContent,
    PopoverPositioner,
    PopoverTrigger,
    ScrollArea,
} from "@lerpz/ui";
import { cn } from "@lerpz/ui/lib/utils";
import { goto } from "$app/navigation";
import {
    type AppNotification,
    notificationStore,
} from "$lib/notifications/notifications.svelte.js";

let open = $state(false);

const notifications = $derived(notificationStore.notifications);
const unreadCount = $derived(notificationStore.unreadCount);
const badgeLabel = $derived(unreadCount > 9 ? "9+" : String(unreadCount));

const relativeTime = new Intl.RelativeTimeFormat(undefined, {
    numeric: "auto",
});

const DIVISIONS: { amount: number; unit: Intl.RelativeTimeFormatUnit }[] = [
    { amount: 60, unit: "seconds" },
    { amount: 60, unit: "minutes" },
    { amount: 24, unit: "hours" },
    { amount: 7, unit: "days" },
    { amount: 4.34524, unit: "weeks" },
    { amount: 12, unit: "months" },
    { amount: Number.POSITIVE_INFINITY, unit: "years" },
];

function formatRelative(timestamp: number): string {
    let duration = (timestamp - Date.now()) / 1000;
    for (const division of DIVISIONS) {
        if (Math.abs(duration) < division.amount) {
            return relativeTime.format(Math.round(duration), division.unit);
        }
        duration /= division.amount;
    }
    return "";
}

function handleSelect(notification: AppNotification) {
    notificationStore.markRead(notification.id);
    if (notification.href) {
        open = false;
        goto(notification.href);
    }
}
</script>

<Popover
    {open}
    onOpenChange={(e: { open: boolean }) => (open = e.open)}
    align="end"
>
    <PopoverTrigger
        class={cn(
            buttonVariants({ variant: "ghost", size: "icon" }),
            "relative",
        )}
        aria-label={unreadCount > 0
            ? `Notifications, ${unreadCount} unread`
            : "Notifications"}
    >
        <Icon icon="fa6-regular:bell" class="text-muted-foreground size-4" />
        {#if unreadCount > 0}
            <span
                class="bg-primary text-primary-foreground absolute -top-0.5 -right-0.5 flex h-4 min-w-4 items-center justify-center rounded-full px-1 text-[10px] leading-none font-semibold"
            >
                {badgeLabel}
            </span>
        {/if}
    </PopoverTrigger>

    <PopoverPositioner>
        <PopoverContent
            class="flex max-h-[calc(100svh-2rem)] w-90 max-w-[calc(100vw-2rem)] flex-col overflow-y-auto rounded-2xl p-0"
        >
            <div
                class="bg-muted/30 flex flex-wrap items-center justify-between gap-2 border-b px-5 py-4"
            >
                <div class="flex flex-col gap-0.5">
                    <span class="text-sm font-semibold tracking-tight"
                        >Notifications</span
                    >
                    <span class="text-muted-foreground text-xs"
                        >{unreadCount > 0
                            ? `${unreadCount} unread ${unreadCount === 1 ? "update" : "updates"}`
                            : "Your workspace updates"}</span
                    >
                </div>
                {#if unreadCount > 0}
                    <button
                        type="button"
                        class="text-muted-foreground hover:bg-accent hover:text-foreground focus-visible:outline-ring rounded-md px-2 py-1 text-xs font-medium transition-colors focus-visible:outline-2 pointer-coarse:min-h-11"
                        onclick={() => notificationStore.markAllRead()}
                    >
                        Mark all read
                    </button>
                {/if}
            </div>

            {#if notifications.length === 0}
                <div
                    class="flex flex-col items-center gap-3 px-6 py-12 text-center"
                >
                    <span
                        class="border-border bg-muted/50 flex size-12 items-center justify-center rounded-2xl border"
                    >
                        <Icon
                            icon="fa6-regular:bell"
                            class="text-muted-foreground size-5"
                        />
                    </span>
                    <div class="flex flex-col gap-1">
                        <p class="text-sm font-medium">You're all caught up.</p>
                        <p
                            class="text-muted-foreground max-w-56 text-xs leading-relaxed"
                        >
                            Updates from your workspace will appear here.
                        </p>
                    </div>
                </div>
            {:else}
                <ScrollArea class="max-h-96" orientation="vertical">
                    <ul class="flex flex-col divide-y">
                        {#each notifications as item (item.id)}
                            <li class="relative">
                                <button
                                    type="button"
                                    onclick={() => handleSelect(item)}
                                    class={cn(
                                        "hover:bg-accent/50 focus-visible:ring-ring flex w-full items-start gap-3 px-5 py-4 text-left transition-colors outline-none focus-visible:ring-2 focus-visible:ring-inset",
                                        !item.read && "bg-accent/30",
                                    )}
                                >
                                    <span
                                        class="bg-muted text-muted-foreground mt-0.5 flex size-8 shrink-0 items-center justify-center rounded-full"
                                    >
                                        <Icon
                                            icon={item.icon ?? "fa6-solid:bell"}
                                            class="size-3.5"
                                        />
                                    </span>
                                    <span
                                        class="flex min-w-0 flex-1 flex-col gap-0.5"
                                    >
                                        <span class="flex items-center gap-2">
                                            <span
                                                class="text-sm font-medium break-words"
                                                >{item.title}</span
                                            >
                                            {#if !item.read}
                                                <span
                                                    class="bg-primary size-2 shrink-0 rounded-full"
                                                    aria-hidden="true"
                                                ></span>
                                                <span class="sr-only"
                                                    >Unread</span
                                                >
                                            {/if}
                                        </span>
                                        {#if item.body}
                                            <span
                                                class="text-muted-foreground text-xs leading-relaxed break-words"
                                                >{item.body}</span
                                            >
                                        {/if}
                                        <span
                                            class="text-muted-foreground text-xs"
                                        >
                                            {formatRelative(item.createdAt)}
                                        </span>
                                    </span>
                                </button>
                            </li>
                        {/each}
                    </ul>
                </ScrollArea>
            {/if}
        </PopoverContent>
    </PopoverPositioner>
</Popover>
