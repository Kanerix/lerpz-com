export interface PublicFilesOptions {
    name: string;
    homeHref: string;
    homeLabel?: string;
    supportHref: string;
    supportLabel?: string;
}

export function createPublicFiles(
    projectRoot: URL,
    options: PublicFilesOptions,
): Promise<{
    assets: string;
    errorTemplate: string;
    plugin: {
        name: string;
        closeBundle(): void;
        configureServer(server: unknown): void;
    };
}>;
