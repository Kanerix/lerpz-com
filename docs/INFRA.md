# Infrastructure

The target is Kubernetes for the whole Lerpz stack, as in [`k8s/`](../k8s),
not Azure Kubernetes Service (AKS) or Azure Container Apps.

## Where each service runs

| Service | Target     | Production domain |
| ------- | ---------- | ----------------- |
| `www`   | Kubernetes | `lerpz.com`       |
| `app`   | Kubernetes | `app.lerpz.com`   |
| `api`   | Kubernetes | `api.lerpz.com`   |
| `artoo` | Kubernetes | `agent.lerpz.com` |
| `forge` | Kubernetes | internal          |

> [!IMPORTANT]
> The production topology below is the target, not a claim about live deployments.
> [`pipeline.yaml`](../.github/workflows/pipeline.yaml) still sends `www` to
> GitHub Pages. Its `deploy-app`, `deploy-api`, `deploy-artoo` and `deploy-forge`
> jobs are commented out. The existing
> [`deploy-container.yaml`](../.github/workflows/deploy-container.yaml) targets
> Azure Container Apps, not Kubernetes, and needs replacing before those jobs
> are enabled. `www` also needs to move to the Kubernetes deployment path.

All five services have container images, including the static `www` site.
[`k8s/justfile`](../k8s/justfile) builds them and loads them directly into kind
for local development, without a registry. Production and staging need an
image registry and a Kubernetes deployment workflow.

`api.lerpz.com` can set host-only cookies by omitting `Domain`. These cookies
can accompany requests from the app to the API without being shared with the
app's hostname. `Domain=lerpz.com` shares a cookie across the parent domain and
all its subdomains; use it only when that broader scope is needed. The API
cannot set `Domain=app.lerpz.com`, which is a sibling domain. Use `Secure` and,
unless browser JavaScript needs to read the cookie, `HttpOnly`.

The app and API are same-site over HTTPS, but still cross-origin. Cookie-based
fetches need `credentials: "include"` and credential-enabled API CORS with an
explicit app origin and allowed headers. The current API CORS configuration
does not enable credentials. Agent management uses bearer tokens with cookies
omitted. The isolated runtime transport follows the same policy.

## Production topology

```mermaid
graph TD
    User

    subgraph k8s[Kubernetes]
        Traefik[Traefik ingress]
        www[www · lerpz.com]
        app[app · app.lerpz.com]
        api[api · api.lerpz.com]
        artoo[artoo · agent.lerpz.com]
        forge[forge · internal]
        Runtime[Agent runtimes]
        KubeAPI[Kubernetes API]

        subgraph data[Data]
            Postgres[(PostgreSQL)]
            Dragonfly[(Dragonfly)]
            Qdrant[(Qdrant)]
            Storage[(S3-storage)]
        end
    end

    EntraID[Entra ID]
    Graph[Microsoft Graph]
    LiteLLM[LiteLLM]

    User -->|HTTPS| Traefik
    Traefik --> www
    Traefik --> app
    Traefik --> api
    Traefik --> artoo
    Traefik -->|authenticated runtime routes| Runtime
    Traefik -.->|internal ForwardAuth| forge
    User -->|OAuth2 / OIDC| EntraID
    app --> api
    app -.->|not wired yet| artoo
    api -->|internal management, shared bearer token| forge
    api --> Postgres
    api --> Dragonfly
    api --> Storage
    api --> LiteLLM
    artoo --> Postgres
    artoo --> Qdrant
    artoo --> LiteLLM
    artoo --> Graph
    forge --> KubeAPI
```

The local SeaweedFS deployment described below is single-node, not a highly
available production storage topology.

Each Rust service validates Entra ID tokens through `lerpz-axum`'s Azure
middleware. For agent management, the browser calls the core API with product
parameters. The API constructs separate Forge requests and translates the results
into public agent responses. It reuses the validated bearer token to authenticate
internal requests. API and Forge must accept the same tenant and token audience.
Forge validates that token and enforces ownership through Kubernetes resource
labels. The frontend uses `POST /api/v1/agents` to create an agent with `name`,
`memory` (`new`, `existing` or `none`) and optional `resource_limits`
(`cpu_millicores`, `memory_mib`). It lists, reads and deletes agents through
`/api/v1/agents` and retained memory through `/api/v1/agent-memory`, using
`/{name}` for individual resources. There is no standalone public memory
creation endpoint.

`artoo` is the app's main agent. It answers questions and helps users navigate
the product's features, grounding answers in a Qdrant collection rather than in
the model alone, and looking the signed-in user up through Microsoft Graph. All
model traffic, including chat, embeddings, image and video generation, is routed
through [LiteLLM](https://docs.litellm.ai) as a gateway rather than to a provider
directly. Provider credentials and Vertex AI configuration live at the proxy.

Artoo needs `/responses` and `/embeddings` under the configured proxy API base.
Its `DEFAULT_EMBEDDING_MODEL` alias must resolve to the same embedding model and
dimensions used to index the existing Qdrant collection. See the
[service configuration](../README.md#configure-the-services) for proxy URL, scoped
key and model alias settings. Do not expose LiteLLM keys to the frontend or inject
them into Forge runtime pods. Generated runtimes do not inherit the API or Artoo
environment.

## Agent management and runtime configuration

The app reads public configuration at runtime through validated `publicEnv`,
not Docker build arguments. In the local cluster, `just secrets` in `k8s/`
loads `svc/app/.env.docker` into `app-env` and the API, Artoo and Forge equivalents
into `api-env`, `artoo-env` and `forge-env`.

| Setting                       | Service       | Local configuration                                                      |
| ----------------------------- | ------------- | ------------------------------------------------------------------------ |
| `PUBLIC_API_URL`              | App           | `https://api.lerpz.local`                                                |
| `PUBLIC_ENTRA_ID_SCOPE`       | App           | The full delegated API scope used for management and runtime access      |
| `PUBLIC_AGENT_RUNTIME_ORIGIN` | App           | Optional; `https://container.lerpz.local`                                |
| `FORGE_URL`                   | API           | `http://forge:5000`, supplied through `api-env`, not by the API manifest |
| `ALLOWED_ORIGINS`             | API and Forge | `https://app.lerpz.local`, a single origin                               |

`FORGE_URL` must be a trusted HTTP or HTTPS origin with no credentials, path,
query or fragment. The API builds Forge requests itself, with redirects,
proxies and retries disabled. Never expose this setting to the frontend.

`PUBLIC_AGENT_RUNTIME_ORIGIN` is a separate HTTPS origin with no credentials,
path, query or fragment. It must match Forge's `AGENT_RUNTIME_ORIGIN`, including
any external port. The isolated runtime transport requires it; agent management
does not. A supplied invalid value fails environment validation.
Before attaching the API bearer token, validate the returned agent `url`
against this origin and require an application path. Keep requests
within that prefix, reject redirects and omit cookies. The public response
contains neither `base_url` nor a separate `runtime_id`.

Direct runtime integration, its UI and an OpenAPI client are not wired yet.
`fetch-agent.ts` is retained as an isolated transport helper. The runtime service
and OpenAPI contract are not available yet; no runtime OpenAPI endpoint is exposed
or consumed.

API and Forge must use the same `ENTRA_ID_TENANT_ID` and `ENTRA_ID_CLIENT_ID`
so both accept the API token's tenant and audience. Their `ENTRA_ID_SCOPE`
settings and the app's `PUBLIC_ENTRA_ID_SCOPE` must identify the same named
delegated permission, not `.default`. Forge checks that permission in `scp`
and requires `oid` and `tid` for ownership. App-only tokens are rejected.
The app's `PUBLIC_ENTRA_ID_CLIENT_ID` identifies its browser registration;
it is not the API audience setting. No separate browser Forge scope, client
secret or on-behalf-of exchange is used.

Forge's manifest supplies `AGENT_RUNTIME_ORIGIN`, `AGENT_RUNTIME_PORT` and
`AGENT_RUNTIME_TLS_SECRET`. Its environment must also set `ADDR=0.0.0.0:5000`,
`KUBE_NAMESPACE=lerpz`, `AGENT_RUNTIME_SERVICE_ACCOUNT=agent-runtime`, a suitable
`AGENT_RUNTIME_IMAGE`, `AGENT_MEMORY_STORAGE_CLASS` (`standard` for local kind)
and `AGENT_MEMORY_DEFAULT_SIZE` (a storage quantity such as `1Gi`). The image
must listen on `0.0.0.0` at the configured runtime port without per-request
environment variables. These infrastructure choices are not public API fields.

After changing environment Secrets, restart the affected app, API, Artoo and
Forge pods. Changing runtime origin, port, image or CORS settings does not
update existing runtimes. Recreate affected agents, reusing retained memory
where needed. Forge remains internal for management, health and documentation;
Traefik calls its ClusterIP Service for runtime ForwardAuth. Do not add a public
Forge route or generate a browser client from its schema.

## Kubernetes resources

[`k8s/manifests/`](../k8s/manifests) is the local reference for the deployment
layout. It places the application and data workloads in the `lerpz` namespace:

- `apps/`: Deployments and internal Services for `www`, `app`, `api`, `artoo`
  and `forge`.
- `infra/`: StatefulSets, Services and persistent volume claims for PostgreSQL,
  Dragonfly, Qdrant and SeaweedFS. SeaweedFS creates its bucket on startup
  without an initialisation Job.
- `ingress/`: Traefik IngressRoutes for the public services, terminating TLS
  with the `lerpz-tls` Secret. Forge creates authenticated runtime routes
  dynamically and has no public management route.
- Per-service environment Secrets for `app`, `api`, `artoo` and `forge`.
  The static `www` site needs no environment configuration.
- Forge's ServiceAccount, namespaced Role and RoleBinding for managing runtime
  resources, plus NetworkPolicies restricting Forge and runtime ingress.

Traefik runs in its own namespace, installed with
[`k8s/traefik/values.yaml`](../k8s/traefik/values.yaml). Entra ID, Microsoft
Graph and LiteLLM remain external integrations, not workload hosting platforms.

## Local Kubernetes

[`k8s/`](../k8s) runs the whole stack on a local [kind](https://kind.sigs.k8s.io/)
cluster with Traefik as the ingress controller, the Kubernetes equivalent of
the root `docker-compose.yml`.

| Host                             | Service                              |
| -------------------------------- | ------------------------------------ |
| `lerpz.local`, `www.lerpz.local` | `www`                                |
| `app.lerpz.local`                | `app`                                |
| `api.lerpz.local`                | `api`                                |
| `agent.lerpz.local`              | `artoo`                              |
| `container.lerpz.local`          | Dynamic runtime Services, HTTPS only |

This is also the practical way to run `forge`, which provisions agent
infrastructure through the Kubernetes API and exits on startup if no cluster
answers. See [Local Kubernetes](../README.md#local-kubernetes).

## Local object storage

Compose and Kubernetes use the digest-pinned `ghcr.io/chrislusf/seaweedfs:4.56`
image with the all-in-one `weed mini` command. The service is named `seaweedfs`.
Its S3 API listens on container port 8333, published on host port 6000 in
Compose. The Admin UI is configured on container port 9001, published on host
port 6001 in Compose.

The API uses `http://seaweedfs:8333` inside Compose or Kubernetes and
`http://localhost:6000` when running directly on the host against Compose.
Local credentials are `lerpz` / `Password123`, with region `us-east-1`
and bucket `lerpz`. See the
[API configuration](../README.md#4-configure-local-object-storage) for the
required environment variables.

Startup creates the bucket without an initialisation Job or container. The
`lerpz` bucket permits anonymous object reads, but not anonymous writes or
bucket listing. This makes local object URLs public; it is not a private
media delivery policy.

SeaweedFS persists `/data` in the `seaweedfs_data` Compose volume or the
`data-seaweedfs-0` Kubernetes PVC. This all-in-one single-node deployment is
for local development, not highly available production storage. See
[STORAGE.md](STORAGE.md) for migration instructions.

## Planned: user media delivery

`api` requires an S3 endpoint and will not start without one. SeaweedFS
supplies that endpoint at `http://seaweedfs:8333` in the local cluster.
The manifests include persistent storage, but no CDN or signed-cookie delivery
configuration. The private origin flow below remains planned and differs from
local anonymous object reads. API-only cookies do not cover `cdn.lerpz.com`;
this flow needs a compatible cookie scope or a separate cookie-setting design.

```mermaid
sequenceDiagram
    actor User
    participant App
    participant API
    participant CDN
    participant Storage

    User->>API: Authorize
    API->>App: Set signed cookie
    App->>CDN: GET cdn.lerpz.com/{media}/{oid}/{id}.jpg
    CDN->>Storage: Fetch (private)
    Storage->>CDN: Image bytes
    CDN->>App: Image bytes
```
