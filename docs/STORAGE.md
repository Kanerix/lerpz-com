# Object storage

[SeaweedFS](https://github.com/seaweedfs/seaweedfs) provides the S3-compatible
store for generated images and videos. Docker Compose and the local Kubernetes
manifests use the digest-pinned `ghcr.io/chrislusf/seaweedfs:4.56` image in
single-node `weed mini` mode. The image supports AMD64 and ARM64. This is a
local setup, not a highly available production deployment.

## Local configuration

Run `just infra` to start the Compose infrastructure. SeaweedFS creates the
`lerpz` bucket on startup. No separate initialisation container is needed.

Configure the API's environment file with:

```dotenv
AWS_ACCESS_KEY_ID=lerpz
AWS_SECRET_ACCESS_KEY=Password123
AWS_REGION=us-east-1
AWS_S3_ENDPOINT=http://localhost:6000
AWS_S3_BUCKET=lerpz
```

For an API running inside Compose or Kubernetes, use
`AWS_S3_ENDPOINT=http://seaweedfs:8333` instead. The API also uses this endpoint
when constructing media URLs. An internal hostname is not browser-accessible
outside that network. Public media delivery needs a browser-accessible endpoint
and the delivery configuration described in [INFRA.md](INFRA.md).

The Compose admin UI is at `http://localhost:6001`. Sign in with `lerpz`
and `Password123`. In Kubernetes, access it with:

```sh
kubectl -n lerpz port-forward svc/seaweedfs 6001:9001
```

These credentials are for local development only. The shared S3 identity file
is `k8s/manifests/infra/seaweedfs-s3.json`. Compose mounts it read-only and
Kustomize generates a Secret from it. The authenticated identity has full S3
access. The `anonymous` identity can read objects in `lerpz`, but cannot list
buckets or objects, upload, or delete. Public reads support the API's unsigned
media URLs. Do not use this policy for private media.

The admin UI credentials use `WEED_ADMIN_USER` and `WEED_ADMIN_PASSWORD` in
Compose and `k8s/manifests/infra/secrets.yaml` in Kubernetes. Change those
separately from the S3 identity file. After changing the S3 identity file,
recreate the Compose container or apply the Kubernetes manifests. Kustomize's
Secret hash triggers a new pod.

Object data and filer metadata both live under `/data`, persisted in the
Compose volume `seaweedfs_data` or Kubernetes PVC `data-seaweedfs-0`. Back up
the whole data directory, not only its volume files. Master telemetry and the
unused WebDAV, Iceberg and Lance endpoints are disabled. The master, volume
and filer interfaces are internal and are not published as host ports or
Kubernetes Service ports. They are not secured for untrusted network access.

## Migrate an existing MinIO store

MinIO and SeaweedFS use different disk formats. Do not mount `minio_data` or
`data-minio-0` into SeaweedFS. Copy objects through S3 instead. The replacement
configuration does not delete the MinIO volume or PVC, and it does not migrate
objects automatically.

Before changing a deployment:

1. Back up the MinIO data and the application database. Record the running
   MinIO image and credentials so the old store can be restarted if needed.
2. Stop API writes. Keep the source store available until the copy is verified.
3. Start SeaweedFS with an empty data volume. The stores must use different
   endpoints during the copy.
4. Copy every object from the source `lerpz` bucket to the destination `lerpz`
   bucket, preserving its key and content type. Keep the bucket name and keys
   unchanged so database storage metadata remains valid.
5. Verify object counts, sizes and representative downloads. Configure the API
   with the SeaweedFS endpoint and credentials, then resume writes.
6. Retain the source backup until the replacement has been checked. Remove the
   old resources only when you no longer need rollback.

### Copy with rclone

Install [rclone](https://rclone.org/install/) and run `rclone config` to create
two remotes named `minio-source` and `seaweedfs-destination`. For each, choose
S3 storage, provider `Other`, and path-style addressing. Configure its endpoint,
access key, secret key and region. The SeaweedFS development values are listed
above. Use the actual source credentials rather than assuming the defaults.

For Compose, the replacement uses host port `6000`, also used by the old
MinIO service. Stop the old container without deleting its volume, then restart
its recorded image with that volume mounted at `/data` and publish its S3 port
on a different free host port. Set the source remote to that endpoint. Keep
SeaweedFS on `http://localhost:6000`.

For Kubernetes, apply the replacement manifests while retaining `svc/minio`
and the MinIO StatefulSet. `kubectl apply -k` does not prune the old resources.
Forward the two S3 services to separate local ports:

```sh
kubectl -n lerpz port-forward svc/minio 6002:9000
kubectl -n lerpz port-forward svc/seaweedfs 6000:8333
```

Run each port-forward in its own terminal. Configure the source remote with
`http://localhost:6002` and the destination with `http://localhost:6000`.

Copy and verify without deleting source or destination objects:

```sh
rclone copy minio-source:lerpz seaweedfs-destination:lerpz --progress
rclone check minio-source:lerpz seaweedfs-destination:lerpz --download
```

This copies current objects, not bucket policies, users, historical object
versions or retention settings. Configure those separately if the source uses
them. Check content types and application media downloads before switching the
API. If verification fails, leave writes stopped and resolve the discrepancy.

After a successful Kubernetes cutover, remove the old workload, Service and
initialisation Job without deleting the PVC:

```sh
kubectl -n lerpz delete statefulset/minio service/minio job/minio-init --ignore-not-found
```

For Compose, remove the old MinIO containers after verification. Do not run
`docker compose down -v` or `just reset` during migration, as those commands
delete data volumes belonging to the active Compose configuration.
