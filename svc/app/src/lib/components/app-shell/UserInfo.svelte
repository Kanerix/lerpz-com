<script lang="ts">
import Icon from "@iconify/svelte";
import {
    Avatar,
    AvatarFallback,
    AvatarImage,
    DropdownMenu,
    DropdownMenuContent,
    DropdownMenuGroup,
    DropdownMenuItem,
    DropdownMenuLabel,
    DropdownMenuSeparator,
    DropdownMenuTrigger,
    SidebarMenu,
    SidebarMenuItem,
    useSidebar,
} from "@lerpz/ui";
import { msalStore } from "$lib/auth/msal.svelte.js";
import { getCurrentUserPhotoUrl } from "$lib/graph/photo.js";

const sidebar = useSidebar();
const account = $derived(msalStore.activeAccount);

let avatarSrc = $state<string | undefined>(undefined);

$effect(() => {
    const accountId = account?.homeAccountId;
    if (!accountId) {
        avatarSrc = undefined;
        return;
    }
    getCurrentUserPhotoUrl().then((url) => {
        avatarSrc = url ?? undefined;
    });
});

const avatarFallback = $derived(
    account?.name
        ?.split(" ")
        .map((n) => n?.[0]?.toUpperCase() ?? "")
        .filter(Boolean)
        .slice(0, 2)
        .join("") || "?",
);
</script>

<SidebarMenu class="min-h-14 w-full justify-center">
    <SidebarMenuItem>
        <DropdownMenu
            side={sidebar.isMobile ? "bottom" : "right"}
            align="end"
            sideOffset={4}
        >
            <DropdownMenuTrigger
                class="flex h-14 min-h-14 w-full items-center gap-3 overflow-hidden rounded-none border-0 bg-transparent px-3 py-2.5 text-sidebar-foreground outline-none transition-[background-color,padding] duration-200 hover:bg-sidebar-accent focus-visible:ring-2 focus-visible:ring-sidebar-ring data-[state=open]:bg-sidebar-accent motion-reduce:transition-none group-data-[state=collapsed]:px-3.5"
            >
                <Avatar class="size-6 shrink-0 pointer-coarse:size-9">
                    <AvatarImage
                        src={avatarSrc ?? ""}
                        alt={account?.name ?? ""}
                    />
                    <AvatarFallback>{avatarFallback}</AvatarFallback>
                </Avatar>
                <div
                    data-sidebar-details
                    aria-hidden={sidebar.state === "collapsed"}
                    class="grid w-[calc(var(--sidebar-width)-5.25rem)] shrink-0 gap-0.5 text-left text-xs leading-tight pointer-coarse:w-[calc(var(--sidebar-width)-6rem)]"
                >
                    <span class="truncate font-medium">{account?.name}</span>
                    <span class="truncate text-xs text-muted-foreground"
                        >{account?.username}</span
                    >
                </div>
                <span class="sr-only">Account menu</span>
                <span data-sidebar-details class="shrink-0">
                    <Icon
                        icon="fa6-solid:angles-up-down"
                        class="size-3 text-sidebar-foreground/50"
                        aria-hidden="true"
                    />
                </span>
            </DropdownMenuTrigger>
            <DropdownMenuContent
                class="w-72 max-w-[calc(100vw-2rem)] rounded-xl p-1.5"
            >
                <DropdownMenuGroup>
                    <DropdownMenuLabel class="p-0 font-normal">
                        <div class="flex flex-col gap-3 px-3 py-3">
                            <span
                                class="text-xs font-medium tracking-[0.12em] text-muted-foreground uppercase"
                                >Signed in</span
                            >
                            <div
                                class="flex min-w-0 items-center gap-3 text-left text-sm"
                            >
                                <Avatar class="h-8 w-8">
                                    <AvatarImage
                                        src={avatarSrc ?? ""}
                                        alt={account?.name ?? ""}
                                    />
                                    <AvatarFallback class="rounded-lg"
                                        >{avatarFallback}</AvatarFallback
                                    >
                                </Avatar>
                                <div
                                    class="grid min-w-0 flex-1 gap-1 text-left text-sm leading-tight"
                                >
                                    <span class="truncate font-medium"
                                        >{account?.name}</span
                                    >
                                    <span
                                        class="truncate text-xs text-muted-foreground"
                                        >{account?.username}</span
                                    >
                                </div>
                            </div>
                        </div>
                    </DropdownMenuLabel>
                </DropdownMenuGroup>
                <DropdownMenuSeparator />
                <DropdownMenuGroup>
                    <DropdownMenuItem value="upgrade">
                        <Icon icon="fa6-solid:wand-magic-sparkles" />
                        Upgrade to Pro
                    </DropdownMenuItem>
                </DropdownMenuGroup>
                <DropdownMenuSeparator />
                <DropdownMenuGroup>
                    <DropdownMenuItem value="account"
                        ><Icon
                            icon="fa6-solid:user-check"
                        />Account</DropdownMenuItem
                    >
                    <DropdownMenuItem value="notifications"
                        ><Icon
                            icon="fa6-regular:bell"
                        />Notifications</DropdownMenuItem
                    >
                </DropdownMenuGroup>
                <DropdownMenuSeparator />
                <DropdownMenuItem
                    value="switch"
                    onclick={() => msalStore.switchAccount()}
                >
                    <Icon icon="fa6-solid:arrow-right-arrow-left" />
                    Switch account
                </DropdownMenuItem>
                <DropdownMenuItem
                    value="logout"
                    onclick={() => msalStore.logoutRedirect()}
                    class="text-muted-foreground hover:text-foreground"
                >
                    <Icon icon="fa6-solid:right-from-bracket" />
                    Log out
                </DropdownMenuItem>
            </DropdownMenuContent>
        </DropdownMenu>
    </SidebarMenuItem>
</SidebarMenu>
