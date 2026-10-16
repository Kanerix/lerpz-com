import type { Model } from "./models.svelte.js";

export type ModelProviderGroup = {
    value: string;
    label: string;
    icon: string;
    models: Model[];
};

/** Resolves a hosting provider's icon without inferring the model's author. */
export function modelProviderIcon(provider: string | null | undefined): string {
    return modelProviderDescriptor(provider).icon;
}

/** Intersects deployment capabilities because requests route by alias alone. */
export function deduplicateModels(models: Model[]): Model[] {
    const aliases = new Map<Model["value"], Model>();

    for (const model of models) {
        const existing = aliases.get(model.value);
        if (!existing) {
            aliases.set(model.value, model);
            continue;
        }

        aliases.set(model.value, {
            ...existing,
            label:
                existing.label === model.label
                    ? existing.label
                    : (model.value ?? ""),
            description:
                existing.description === model.description
                    ? existing.description
                    : "",
            provider:
                existing.provider === model.provider ? existing.provider : "",
            modalities: existing.modalities.filter((modality) =>
                model.modalities.includes(modality),
            ),
            reasoning: existing.reasoning && model.reasoning,
        });
    }

    return [...aliases.values()];
}

/** Reconciles a persisted alias only once its modality catalogue has loaded. */
export function resolveModelSelection(
    models: Model[],
    value: string | null,
    isLoading: boolean,
): string | null {
    if (isLoading || models.some((model) => model.value === value))
        return value;
    return models[0]?.value ?? null;
}

export function groupModelsByProvider(models: Model[]): ModelProviderGroup[] {
    const groups = new Map<string, ModelProviderGroup>();

    for (const model of deduplicateModels(models)) {
        const provider = modelProviderDescriptor(model.provider);
        const group = groups.get(provider.value);
        if (group) {
            group.models.push(model);
        } else {
            groups.set(provider.value, { ...provider, models: [model] });
        }
    }

    for (const group of groups.values()) {
        group.models.sort((a, b) => a.label.localeCompare(b.label));
    }

    return [...groups.values()].sort((a, b) => a.label.localeCompare(b.label));
}

function modelProviderDescriptor(
    provider: string | null | undefined,
): Omit<ModelProviderGroup, "models"> {
    const normalisedProvider = provider?.trim().toLowerCase() ?? "";
    const value =
        normalisedProvider === "vertex_ai" ||
        normalisedProvider.startsWith("vertex_ai-")
            ? "google"
            : normalisedProvider;

    switch (value) {
        case "anthropic":
            return {
                value: "anthropic",
                label: "Anthropic",
                icon: "simple-icons:anthropic",
            };
        case "azure":
        case "azure_ai":
            return {
                value: "azure",
                label: "Microsoft Azure",
                icon: "logos:microsoft-azure",
            };
        case "bedrock":
        case "bedrock_converse":
            return {
                value: "bedrock",
                label: "AWS Bedrock",
                icon: "fa6-brands:aws",
            };
        case "gemini":
        case "google":
            return {
                value: "google",
                label: "Google Cloud",
                icon: "logos:google-cloud",
            };
        case "openai":
            return {
                value: "openai",
                label: "OpenAI",
                icon: "simple-icons:openai",
            };
        case "xai":
            return { value: "xai", label: "xAI", icon: "bxl:xai" };
        default:
            return {
                value,
                label: value || "Unknown provider",
                icon: "fa6-solid:robot",
            };
    }
}
