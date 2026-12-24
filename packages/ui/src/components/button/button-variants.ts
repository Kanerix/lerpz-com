import { cva, type VariantProps } from "class-variance-authority";

export const buttonVariants = cva(
    [
        "inline-flex max-w-full min-w-0 shrink-0 flex-wrap items-center justify-center text-center whitespace-normal",
        "rounded-lg border border-transparent bg-clip-padding transition-[background-color,border-color,box-shadow,transform] duration-150 active:not-disabled:scale-[0.98] motion-reduce:transition-none motion-reduce:active:scale-100",
        "cursor-pointer text-sm font-medium outline-none select-none",
        "[&_svg]:pointer-events-none [&_svg]:shrink-0",
        "[&_svg:not([class*='size-'])]:size-4",
        "focus-visible:border-ring focus-visible:ring-ring",
        "focus-visible:ring-[3px]",
        "disabled:pointer-events-none disabled:opacity-50",
        "aria-invalid:border-destructive aria-invalid:ring-destructive/20",
        "dark:aria-invalid:ring-destructive/40 aria-invalid:ring-[3px]",
    ],
    {
        variants: {
            variant: {
                default:
                    "bg-primary text-primary-foreground hover:bg-primary/90 shadow-xs",
                outline:
                    "border-border bg-card text-card-foreground hover:border-input hover:bg-accent shadow-xs",
                secondary:
                    "bg-secondary text-secondary-foreground hover:bg-secondary/80",
                ghost: "hover:bg-muted hover:text-foreground",
                destructive:
                    "bg-destructive/10 hover:bg-destructive/20 text-destructive",
                link: "text-primary underline-offset-4 hover:underline",
            },
            size: {
                default: "h-auto min-h-10 gap-1.5 px-3 py-2",
                xs: "h-auto min-h-6 gap-1 px-2.5 py-0.5 text-xs [&_svg:not([class*='size-'])]:size-3",
                sm: "h-auto min-h-9 gap-1 px-3 py-1.5",
                lg: "h-auto min-h-11 gap-2 px-5 py-2.5",
                icon: "size-10",
                "icon-xs": "size-6 [&_svg:not([class*='size-'])]:size-3",
                "icon-sm": "size-9",
                "icon-lg": "size-10",
            },
        },
        defaultVariants: {
            variant: "default",
            size: "default",
        },
    },
);

export type ButtonVariants = VariantProps<typeof buttonVariants>;
