import { createPublicFiles } from "@lerpz/ui/public-files";
import adapter from "@sveltejs/adapter-static";
import type { Config } from "@sveltejs/kit";
import { vitePreprocess } from "@sveltejs/vite-plugin-svelte";

function isBasePath(value: string): value is "" | `/${string}` {
    return value === "" || (value.startsWith("/") && !value.endsWith("/"));
}

const base = process.env.BASE_PATH ?? "";
if (!isBasePath(base)) {
    throw new Error(
        "BASE_PATH must be empty or start with '/' without a trailing slash.",
    );
}

export const publicFiles = await createPublicFiles(
    new URL(".", import.meta.url),
    {
        name: "Lerpz brand centre",
        homeHref: "https://brand.lerpz.com/",
        homeLabel: "Back to the brand centre",
        supportHref: "mailto:kas@lerpz.com",
        supportLabel: "Ask about the brand",
    },
);

const config: Config = {
    preprocess: vitePreprocess(),
    kit: {
        files: {
            assets: publicFiles.assets,
            errorTemplate: publicFiles.errorTemplate,
        },
        adapter: adapter({
            pages: "build",
            assets: "build",
            fallback: undefined,
            precompress: false,
            strict: true,
        }),
        alias: {
            $lib: "./src/lib",
        },
        paths: {
            base,
            relative: false,
        },
    },
};

export default config;
