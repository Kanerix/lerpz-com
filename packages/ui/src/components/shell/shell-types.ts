import type { Snippet } from "svelte";

export type ShellLink = {
    label: string;
    href: string;
    icon?: string;
    external?: boolean;
    active?: boolean;
    download?: string | boolean;
};

export type ShellActionProps = {
    children: Snippet;
    href?: string;
    onclick?: () => void;
    disabled?: boolean;
    busy?: boolean;
    class?: string;
};

export type ShellHeaderProps = {
    variant?: "site" | "workspace";
    leading: Snippet;
    navigation?: Snippet;
    actions?: Snippet;
    class?: string;
};

export type ShellNavLinkProps = {
    item: ShellLink;
    currentPath?: string;
    class?: string;
};

export type ShellNavigationProps = {
    links: ShellLink[];
    currentPath?: string;
    label?: string;
    vertical?: boolean;
};

export type SiteHeaderProps = {
    name: string;
    homeHref: string;
    logoSrc?: string;
    links: ShellLink[];
    currentPath?: string;
    actions?: Snippet;
    mobileActions?: Snippet;
    navigationLabel?: string;
};

export type SiteShellProps = {
    header: Snippet;
    footer?: Snippet;
    notice?: Snippet;
    children: Snippet;
    mainId?: string;
    class?: string;
};

export type SiteFooterGroup = {
    label: string;
    links: ShellLink[];
};

export type SiteFooterProps = {
    name: string;
    homeHref: string;
    logoSrc?: string;
    description?: string;
    groups: SiteFooterGroup[];
    copyright?: string;
    note?: string;
};
