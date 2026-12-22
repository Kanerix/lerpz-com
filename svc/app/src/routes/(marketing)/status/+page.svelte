<script lang="ts">
import Icon from "@iconify/svelte";
import {
    Badge,
    Button,
    Card,
    CardDescription,
    CardHeader,
    CardTitle,
    Skeleton,
} from "@lerpz/ui";
import { createQuery } from "@tanstack/svelte-query";
import { getHealthCheckUrl } from "$lib/api/health/health.js";
import type { HealthCheckResponse } from "$lib/api/models";
import { publicEnv } from "$lib/env.js";
import { queryKeys } from "$lib/query/keys.js";

type ServiceStatus = "operational" | "outage" | "unknown";

// The health endpoint returns 200 when everything is healthy and 503 when a
// dependency is down, but *both* responses carry the same HealthCheckResponse body
// describing each component. Only unexpected statuses (e.g. 500) or network
// failures are treated as real errors. We bypass the generated client here
// because its shared fetch mutator throws away the body on any non-2xx status.
async function fetchHealth(signal: AbortSignal): Promise<HealthCheckResponse> {
    const response = await fetch(
        `${publicEnv.PUBLIC_API_URL.replace(/\/$/, "")}${getHealthCheckUrl()}`,
        { signal, credentials: "omit", cache: "no-store" },
    );
    if (response.status === 200 || response.status === 503) {
        return (await response.json()) as HealthCheckResponse;
    }
    throw new Error(`Health check failed with status ${response.status}`);
}

const query = createQuery(() => ({
    queryKey: queryKeys.health.status(),
    queryFn: ({ signal }: { signal: AbortSignal }) => fetchHealth(signal),
    refetchInterval: 30_000,
    // This page *is* the error surface. It reports outages inline and polls,
    // so it opts out of the global error dialog.
    meta: { skipGlobalErrorDialog: true },
}));

const statusMeta: Record<
    ServiceStatus,
    {
        label: string;
        icon: string;
        badgeVariant: "default" | "secondary" | "destructive" | "outline";
        dot: string;
        text: string;
    }
> = {
    operational: {
        label: "Operational",
        icon: "fa6-solid:circle-check",
        badgeVariant: "default",
        dot: "bg-chart-2",
        text: "text-chart-2",
    },
    outage: {
        label: "Outage",
        icon: "fa6-solid:circle-xmark",
        badgeVariant: "destructive",
        dot: "bg-destructive",
        text: "text-destructive",
    },
    unknown: {
        label: "Unknown",
        icon: "fa6-solid:circle-question",
        badgeVariant: "secondary",
        dot: "bg-muted-foreground",
        text: "text-muted-foreground",
    },
};

const components: {
    key: keyof HealthCheckResponse;
    name: string;
    description: string;
    icon: string;
}[] = [
    {
        key: "database",
        name: "Database",
        description: "Primary PostgreSQL data store.",
        icon: "fa6-solid:database",
    },
    {
        key: "redis",
        name: "Cache",
        description: "Redis cache and session store.",
        icon: "fa6-solid:bolt",
    },
    {
        key: "s3",
        name: "Object Storage",
        description: "S3-compatible file and image storage.",
        icon: "fa6-solid:cloud",
    },
];

const health = $derived(query.data);

// A thrown query error means the health endpoint itself was unreachable or
// returned an unexpected status, so we genuinely don't know the components.
const apiUp = $derived(!query.isError);

function componentStatus(key: keyof HealthCheckResponse): ServiceStatus {
    if (query.isLoading || !apiUp || !health) return "unknown";
    return health[key] ? "operational" : "outage";
}

const services = $derived(
    components.map((c) => ({ ...c, status: componentStatus(c.key) })),
);

const worstStatus = $derived.by<ServiceStatus>(() => {
    if (query.isLoading) return "unknown";
    if (!apiUp) return "outage";
    return services.some((s) => s.status === "outage")
        ? "outage"
        : "operational";
});

const summary = $derived.by(() => {
    if (query.isLoading) return "Checking system status…";
    if (!apiUp) return "API unreachable";
    if (worstStatus === "outage") return "Some systems are down";
    return "All systems operational";
});

const lastUpdated = $derived.by(() => {
    const at = Math.max(query.dataUpdatedAt, query.errorUpdatedAt);
    return at
        ? new Date(at).toLocaleString("en-GB", {
              dateStyle: "medium",
              timeStyle: "short",
          })
        : null;
});
</script>

<svelte:head>
    <title>Status | Lerpz AI</title>
    <meta name="description" content="Live status of Lerpz AI services.">
</svelte:head>

<section class="enter flex flex-col gap-6 py-12 md:py-16">
    <h1 class="page-title">Service status</h1>

    <div
        class="flex flex-col gap-4 rounded-2xl border border-border bg-card p-6 sm:flex-row sm:items-center sm:justify-between"
    >
        <div class="flex min-w-0 items-center gap-4">
            <span class="relative flex size-3 shrink-0">
                {#if query.isLoading}
                    <span
                        class="relative inline-flex size-3 rounded-full {statusMeta[
                            worstStatus
                        ].dot}"
                    ></span>
                {:else}
                    <span
                        class="absolute inline-flex h-full w-full animate-ping rounded-full opacity-75 {statusMeta[
                            worstStatus
                        ].dot}"
                    ></span>
                    <span
                        class="relative inline-flex size-3 rounded-full {statusMeta[
                            worstStatus
                        ].dot}"
                    ></span>
                {/if}
            </span>
            <div class="flex flex-col gap-0.5">
                <h2
                    class="text-xl font-semibold tracking-tight {statusMeta[
                        worstStatus
                    ].text}"
                >
                    {summary}
                </h2>
                <p class="text-sm text-muted-foreground">
                    {#if lastUpdated}
                        Last checked {lastUpdated}
                    {:else}
                        Fetching latest data…
                    {/if}
                </p>
            </div>
        </div>
        <div class="flex items-center gap-3">
            <Badge
                variant={statusMeta[worstStatus].badgeVariant}
                class="w-fit gap-1.5"
            >
                <Icon icon={statusMeta[worstStatus].icon} class="size-3.5" />
                {statusMeta[worstStatus].label}
            </Badge>
            <Button
                variant="outline"
                size="sm"
                onclick={() => query.refetch()}
                disabled={query.isFetching}
            >
                <Icon
                    icon="fa6-solid:arrows-rotate"
                    class="size-3.5 {query.isFetching ? "animate-spin" : ""}"
                />
                Refresh
            </Button>
        </div>
    </div>
</section>

<section class="enter flex flex-col gap-6 py-12 md:py-16">
    <div class="flex flex-col gap-2">
        <h2 class="text-2xl font-semibold tracking-tight">Services</h2>
        <p class="text-muted-foreground">
            Live status of the core components powering Lerpz AI.
        </p>
    </div>

    <div class="grid grid-cols-1 gap-4 md:grid-cols-3">
        {#each services as service (service.key)}
            {@const meta = statusMeta[service.status]}
            <Card>
                <CardHeader>
                    <div class="mb-3 flex items-center justify-between gap-3">
                        <div
                            class="flex size-9 items-center justify-center rounded-lg bg-muted text-muted-foreground"
                        >
                            <Icon icon={service.icon} class="size-5" />
                        </div>
                        {#if query.isLoading}
                            <Skeleton class="h-5 w-24 rounded-full" />
                        {:else}
                            <Badge variant={meta.badgeVariant} class="gap-1.5">
                                <Icon icon={meta.icon} class="size-3" />
                                {meta.label}
                            </Badge>
                        {/if}
                    </div>
                    <CardTitle class="text-base font-semibold"
                        >{service.name}</CardTitle
                    >
                    <CardDescription class="text-sm leading-relaxed"
                        >{service.description}</CardDescription
                    >
                </CardHeader>
            </Card>
        {/each}
    </div>

    {#if !query.isLoading && !apiUp}
        <p
            class="rounded-lg border border-destructive/30 bg-destructive/10 px-4 py-3 text-sm text-destructive"
        >
            We couldn't reach the health endpoint. Component statuses may be
            inaccurate.
        </p>
    {/if}
</section>
