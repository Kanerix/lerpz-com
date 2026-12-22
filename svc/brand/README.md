# Lerpz brand centre

The public brand centre at [brand.lerpz.com](https://brand.lerpz.com), built
with SvelteKit and hosted on Cloudflare Pages.

## Local development

Install Bun, then run these commands from the repository root:

```sh
bun install
bun run dev:brand
```

To build the site:

```sh
bun --filter @lerpz/brand build
```

The generated site is in `svc/brand/build`.

## Deployment

Create a Cloudflare Pages **Direct Upload** project with production branch
`main`. In GitHub, open **Settings > Secrets and variables > Actions** and add:

| Kind     | Name                       | Value                                                           |
| -------- | -------------------------- | --------------------------------------------------------------- |
| Variable | `CLOUDFLARE_ACCOUNT_ID`    | Your Cloudflare account ID.                                     |
| Variable | `CLOUDFLARE_BRAND_PROJECT` | Your Pages project name.                                        |
| Secret   | `CLOUDFLARE_API_TOKEN`     | A token with Cloudflare Pages Edit permission for your account. |

Changes to the site deploy automatically from `main` after checks pass. To
start a deployment manually, open **Actions > Pipeline > Run workflow**,
select `main`, and tick **Force deploy brand**.
