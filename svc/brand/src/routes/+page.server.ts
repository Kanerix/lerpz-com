import stylesheet from "../../../../packages/ui/src/styles/globals.css?raw";
import type { PageServerLoad } from "./$types";

const palette = [
    {
        token: "primary",
        label: "Brand blue",
        purpose: "One accent. Use it for the most important action or detail.",
    },
    {
        token: "background",
        label: "Background",
        purpose: "Pearl in light mode. Midnight in dark mode.",
    },
    {
        token: "foreground",
        label: "Foreground",
        purpose: "Headings and body text.",
    },
    {
        token: "muted",
        label: "Muted",
        purpose: "Quiet surfaces and supporting panels.",
    },
    {
        token: "muted-foreground",
        label: "Muted foreground",
        purpose: "Secondary text and captions.",
    },
    {
        token: "border",
        label: "Border",
        purpose: "Hairlines that separate content.",
    },
    {
        token: "card",
        label: "Surface",
        purpose: "A distinct surface for controls, panels and artwork.",
    },
    {
        token: "chart-2",
        label: "Sea glass",
        purpose: "A supporting colour for artwork and data, not actions.",
    },
    {
        token: "chart-3",
        label: "Apricot",
        purpose: "A warm counterpoint in artwork and data visualisation.",
    },
];

export const load: PageServerLoad = () => {
    const light = stylesheet.match(/:root\s*\{([^}]+)\}/)?.[1];
    const dark = stylesheet.match(/\.dark\s*\{([^}]+)\}/)?.[1];
    if (!light || !dark)
        throw new Error("The shared theme blocks are missing.");

    return {
        colours: palette.map((colour) => {
            const declaration = new RegExp(`--${colour.token}:\\s*([^;]+);`);
            const lightValue = light.match(declaration)?.[1]?.trim();
            const darkValue = dark.match(declaration)?.[1]?.trim();
            if (!lightValue || !darkValue) {
                throw new Error(
                    `The shared colour ${colour.token} is missing.`,
                );
            }
            return { ...colour, light: lightValue, dark: darkValue };
        }),
    };
};
