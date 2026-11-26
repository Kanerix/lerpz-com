import { cva } from "class-variance-authority";

export const shellHeaderVariants = cva(
    "sticky top-0 z-50 min-h-20 border-b border-border bg-background/90 text-foreground backdrop-blur-xl",
);

export const shellHeaderRowVariants = cva(
    "mx-auto flex min-h-[calc(5rem-1px)] w-full min-w-0 flex-wrap items-center justify-between gap-3 px-5 py-3 sm:gap-4 sm:px-8",
    {
        variants: {
            variant: {
                site: "max-w-6xl",
                workspace: "max-w-none",
            },
        },
        defaultVariants: { variant: "site" },
    },
);

export const shellNavLinkVariants = cva(
    "inline-flex min-h-11 min-w-0 max-w-full items-center gap-2 rounded-lg px-3 py-2 text-sm font-medium wrap-anywhere transition-colors duration-150 motion-reduce:transition-none focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ring",
    {
        variants: {
            active: {
                true: "bg-muted text-foreground",
                false: "text-muted-foreground hover:bg-muted hover:text-foreground",
            },
        },
        defaultVariants: { active: false },
    },
);

export const shellNavigationVariants = cva("flex min-w-0 gap-1", {
    variants: {
        vertical: {
            true: "flex-col items-stretch",
            false: "flex-wrap items-center",
        },
    },
    defaultVariants: { vertical: false },
});
