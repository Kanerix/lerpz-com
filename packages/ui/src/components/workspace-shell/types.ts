import type { ShellLink } from "../shell/shell-types.js";

export type SidebarCategory = {
    label: string;
    href: string;
    icon: string;
    items: ShellLink[];
};
