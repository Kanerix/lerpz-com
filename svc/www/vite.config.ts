import { sveltekit } from "@sveltejs/kit/vite";
import tailwindcss from "@tailwindcss/vite";
import { defineConfig } from "vite";
import { publicFiles } from "./svelte.config";

export default defineConfig({
    plugins: [publicFiles.plugin, tailwindcss(), sveltekit()],
    server: {
        port: 3000,
    },
});
