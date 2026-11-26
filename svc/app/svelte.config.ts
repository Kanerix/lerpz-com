import { createPublicFiles } from "@lerpz/ui/public-files";
import adapter from "@sveltejs/adapter-node";
import type { Config } from "@sveltejs/kit";
import { vitePreprocess } from "@sveltejs/vite-plugin-svelte";

export const publicFiles = await createPublicFiles(
    new URL(".", import.meta.url),
    {
        name: "Lerpz AI",
        homeHref: "https://app.lerpz.com/",
        homeLabel: "Back to Lerpz AI",
        supportHref: "https://lerpz.com/contact",
        supportLabel: "Contact Lerpz",
    },
);

const config: Config = {
    preprocess: vitePreprocess(),
    kit: {
        files: {
            assets: publicFiles.assets,
            errorTemplate: publicFiles.errorTemplate,
        },
        adapter: adapter(),
        alias: {
            $lib: "./src/lib",
        },
    },
};

export default config;
