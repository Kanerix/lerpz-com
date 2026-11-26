import { cva, type VariantProps } from "class-variance-authority";

export const buttonVariants = cva(
    [
        "inline-flex min-w-0 max-w-full shrink-0 flex-wrap items-center justify-center whitespace-normal text-center",
        "rounded-lg border border-transparent bg-clip-padding transition-[background-color,border-color,box-shadow,transform] duration-150 motion-reduce:transition-none active:not-disabled:scale-[0.98] motion-reduce:active:scale-100",
        "text-sm font-medium select-none outline-none cursor-pointer",
        "[&_svg]:pointer-events-none [&_svg]:shrink-0",
        "[&_svg:not([class*='size-'])]:size-4",
        "focus-visible:border-ring focus-visible:ring-ring",
        "focus-visible:ring-[3px]",
        "disabled:pointer-events-none disabled:opacity-50",
        "aria-invalid:border-destructive aria-invalid:ring-destructive/20",
        "aria-invalid:ring-[3px] dark:aria-invalid:ring-destructive/40",
    ],
    {
        variants: {
            variant: {
                default:
                    "bg-primary text-primary-foreground shadow-xs hover:bg-primary/90",
                outline:
                    "border-border bg-card text-card-foreground shadow-xs hover:border-input hover:bg-accent",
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
