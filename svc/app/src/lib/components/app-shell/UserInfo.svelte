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

<SidebarMenu class="w-full">
    <SidebarMenuItem>
        <DropdownMenu
            side={sidebar.isMobile ? "bottom" : "right"}
            align="end"
            sideOffset={4}
        >
            <DropdownMenuTrigger
                class="flex min-h-14 w-full items-center gap-3 py-2 rounded-xl border border-sidebar-border bg-sidebar-accent/40 px-2.5 text-sidebar-foreground outline-none transition-colors hover:bg-sidebar-accent focus-visible:ring-2 focus-visible:ring-sidebar-ring data-[state=open]:bg-sidebar-accent group-data-[state=collapsed]:size-8 group-data-[state=collapsed]:min-h-8 pointer-coarse:group-data-[state=collapsed]:min-h-11 pointer-coarse:group-data-[state=collapsed]:min-w-11 group-data-[state=collapsed]:rounded-lg group-data-[state=collapsed]:border-0 group-data-[state=collapsed]:p-0"
            >
                <Avatar class="h-8 w-8 shrink-0">
                    <AvatarImage
                        src={avatarSrc ?? ""}
                        alt={account?.name ?? ""}
                    />
                    <AvatarFallback>{avatarFallback}</AvatarFallback>
                </Avatar>
                <div
                    class="grid min-w-0 flex-1 gap-1 text-left text-sm leading-tight group-data-[state=collapsed]:sr-only"
                >
                    <span class="truncate font-medium">{account?.name}</span>
                    <span class="truncate text-xs text-sidebar-foreground"
                        >{account?.username}</span
                    >
                </div>
                <span class="sr-only">Account menu</span>
                <Icon
                    icon="fa6-solid:angles-up-down"
                    class="ml-auto size-3 shrink-0 text-sidebar-foreground/50 group-data-[state=collapsed]:hidden"
                />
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
