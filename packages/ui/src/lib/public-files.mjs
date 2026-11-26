import { createHash } from "node:crypto";
import { cp, mkdir, readFile, rm, writeFile } from "node:fs/promises";
import { isAbsolute, relative, resolve } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { compile } from "svelte/compiler";
import { render } from "svelte/server";

const uiAssets = fileURLToPath(new URL("../assets/", import.meta.url));
const documentSource = fileURLToPath(
    new URL("../components/error-page/ErrorDocument.svelte", import.meta.url),
);
const scrollbarSource = fileURLToPath(
    new URL("../styles/scrollbar.css", import.meta.url),
);

export async function createPublicFiles(projectRoot, options) {
    const root = fileURLToPath(projectRoot);
    const localAssets = resolve(root, "static");
    const generated = resolve(root, ".svelte-kit");
    const assets = resolve(generated, "ui-public");
    const errorTemplate = resolve(generated, "ui-error.html");
    const documentModule = resolve(generated, "ui-error-document.mjs");

    async function prepare() {
        const [source, logoMarkup, artworkMarkup, scrollbar] =
            await Promise.all([
                readFile(documentSource, "utf8"),
                readFile(resolve(uiAssets, "lerpz.svg"), "utf8"),
                readFile(
                    resolve(uiAssets, "artwork-error-unavailable.svg"),
                    "utf8",
                ),
                readFile(scrollbarSource, "utf8"),
            ]);
        const compiled = compile(source, {
            filename: documentSource,
            generate: "server",
            css: "external",
        });
        await mkdir(generated, { recursive: true });
        await writeFile(documentModule, compiled.js.code);
        const moduleUrl = pathToFileURL(documentModule);
        moduleUrl.searchParams.set(
            "source",
            createHash("sha256").update(source).digest("hex"),
        );
        const { default: ErrorDocument } = await import(moduleUrl.href);
        const rendered = render(ErrorDocument, {
            props: {
                siteName: options.name,
                homeHref: options.homeHref,
                homeLabel: options.homeLabel,
                supportHref: options.supportHref,
                supportLabel: options.supportLabel,
                logoMarkup,
                artworkMarkup,
            },
        });
        await writeFile(
            errorTemplate,
            `<!doctype html>\n<html lang="en"><head><meta charset="utf-8">${rendered.head}<style>${compiled.css?.code ?? ""}\n${scrollbar}</style></head><body>${rendered.body}</body></html>\n`,
        );
        await rm(assets, { recursive: true, force: true });
        await mkdir(assets, { recursive: true });
        try {
            await cp(localAssets, assets, { recursive: true });
        } catch (error) {
            if (error.code !== "ENOENT") throw error;
        }
        await cp(uiAssets, assets, { recursive: true });
    }

    await prepare();
    let cleanup = () => {};

    return {
        assets,
        errorTemplate,
        plugin: {
            name: "lerpz-ui-public-files",
            closeBundle() {
                cleanup();
            },
            configureServer(server) {
                cleanup();
                const watched = [
                    uiAssets,
                    localAssets,
                    documentSource,
                    scrollbarSource,
                ];
                server.watcher.add(watched);
                let pending = Promise.resolve();
                let closed = false;
                function onChange(_event, file) {
                    const changed = resolve(file);
                    if (
                        !watched.some((path) => {
                            const child = relative(path, changed);
                            return (
                                child === "" ||
                                (!child.startsWith("..") && !isAbsolute(child))
                            );
                        })
                    )
                        return;
                    pending = pending
                        .then(async () => {
                            if (closed) return;
                            await prepare();
                            await server.restart();
                        })
                        .catch((error) => {
                            server.config.logger.error(
                                `Failed to prepare shared UI files: ${error.stack ?? error}`,
                            );
                        });
                }
                server.watcher.on("all", onChange);
                cleanup = () => {
                    closed = true;
                    server.watcher.off("all", onChange);
                };
            },
        },
    };
}
