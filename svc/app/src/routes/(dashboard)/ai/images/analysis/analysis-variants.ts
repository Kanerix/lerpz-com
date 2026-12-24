import { cva } from "class-variance-authority";

/** Image thumbnail in the source picker, one of which is the analysed image. */
export const thumbnailVariants = cva(
    [
        "group relative aspect-square cursor-pointer overflow-hidden rounded-lg",
        "bg-muted/30 border transition outline-none",
        "focus-visible:outline-ring focus-visible:outline-2 focus-visible:outline-offset-2",
    ],
    {
        variants: {
            selected: {
                true: "border-primary ring-primary ring-2",
                false: "border-border hover:border-primary/50",
            },
        },
        defaultVariants: { selected: false },
    },
);

/** Drop zone for a user-supplied image, highlighted while a file is over it. */
export const dropZoneVariants = cva(
    [
        "flex flex-1 cursor-pointer flex-col items-center justify-center gap-3",
        "rounded-xl border border-dashed px-4 py-16 text-center transition",
    ],
    {
        variants: {
            dragging: {
                true: "border-primary bg-primary/5",
                false: "border-border hover:border-primary/50",
            },
        },
        defaultVariants: { dragging: false },
    },
);
