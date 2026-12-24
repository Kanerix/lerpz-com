import { cva, type VariantProps } from "class-variance-authority";

export const badgeVariants = cva(
    [
        "inline-flex items-center px-2.5 py-0.5 text-xs font-semibold",
        "rounded-lg border transition-colors",
    ],
    {
        variants: {
            variant: {
                default:
                    "bg-primary text-primary-foreground border-transparent",
                secondary:
                    "bg-secondary text-secondary-foreground border-transparent",
                destructive:
                    "bg-destructive text-destructive-foreground border-transparent",
                outline: "text-foreground",
            },
        },
        defaultVariants: { variant: "default" },
    },
);

export type BadgeVariants = VariantProps<typeof badgeVariants>;
