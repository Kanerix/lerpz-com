# Lerpz brand centre

`@lerpz/brand` is the public, one-page brand centre at
https://brand.lerpz.com. It presents the UI tokens and assets used by Lerpz
interfaces, including colours, typography and logos. Treat it as a reference
for the actual interface styles and assets, not a separate visual identity.
Everything published here is public. Do not include internal material or
secrets.

Colour values are read from `packages/ui/src/styles/globals.css` at build time.
All three frontends share this palette. General logo, icon and artwork files
are owned by `packages/ui/src/assets`.

Orbit, Flow and Landscape are original decorative illustrations. The shared
`Artwork` component adapts them to the active theme. SVG downloads use the
light palette. Their canonical filenames are `artwork-orbit.svg`,
`artwork-flow.svg` and `artwork-landscape.svg`. The UI public-file helper
publishes them into `.svelte-kit/ui-public` for development and builds. Do not
keep copied assets in service source directories. Illustrations are separate
from the logo and are not generated product output.

The site uses SvelteKit with a static build. Its output is `svc/brand/build`
and needs no application server. Cloudflare Pages serves these files through
Direct Upload. The `www` site uses its separate GitHub Pages deployment.

## Local development

Install Bun, then run these commands from the repository root:

```sh
bun install
bun run dev:brand
```

Open http://localhost:3002. Run the package commands from the same directory:

```sh
bun --filter @lerpz/brand build
bun --filter @lerpz/brand check
bun --filter @lerpz/brand lint
```

## Cloudflare setup

Create a Cloudflare Pages Direct Upload project in the account that will host
this site. Choose a project name and set its production branch to `main`.
The workflow requires an existing project and does not create one. You can
create it interactively with Wrangler 4:

```sh
bunx wrangler@4 login
bunx wrangler@4 pages project create
```

Select the intended account and enter your chosen project name and `main`
when prompted. Direct Upload projects cannot switch to Git integration;
create a separate project if you need that deployment method.

In GitHub repository settings, under **Secrets and variables > Actions**, set:

| Kind | Name | Value |
| --- | --- | --- |
| Variable | `CLOUDFLARE_ACCOUNT_ID` | ID of the account containing the Pages project. |
| Variable | `CLOUDFLARE_BRAND_PROJECT` | Exact name of the Direct Upload project you created. |
| Secret | `CLOUDFLARE_API_TOKEN` | Cloudflare API token for deployment. |

Create a custom API token with **Account > Cloudflare Pages > Edit** and
restrict its account resources to the hosting account. This is the minimum
permission needed for Pages deployment. Do not grant DNS Edit or use a Global
API Key. Configure the custom domain separately through the dashboard.

The pipeline detects changes to `svc/brand`, shared packages and the root Bun
and TypeScript configuration. Deployment
runs only on `main` after the existing checks pass. To deploy without a
matching change, run **Pipeline** manually on `main` with **Force deploy
brand** selected. Force deployment does not bypass checks or the branch gate.

CI installs dependencies from the root with `bun install --frozen-lockfile`,
builds `@lerpz/brand`, then uploads `svc/brand/build` with Wrangler 4:

```sh
bunx wrangler@4 pages deploy svc/brand/build --project-name <PROJECT_NAME> --branch main
```

The workflow passes the configured account ID and API token through
`CLOUDFLARE_ACCOUNT_ID` and `CLOUDFLARE_API_TOKEN`. No credentials belong in
site code or build output.

## Custom domain

After the first deployment, verify the site at the `pages.dev` URL shown in
the Pages dashboard. Use the assigned URL rather than assuming it matches
the project name.

In **Workers & Pages**, select the project, open **Custom domains**, then
choose **Set up a domain** and add `brand.lerpz.com`. Associate the domain
with the Pages project before changing DNS. A CNAME alone does not register
the domain with Pages and can produce a 522 error.

If `lerpz.com` is a Cloudflare-managed zone, confirm the DNS record offered by
the dashboard. Otherwise, add a CNAME named `brand` at your DNS provider,
pointing to the assigned `pages.dev` hostname. Wait for the custom domain to
become active, then verify https://brand.lerpz.com. Leave the `www` DNS
records and GitHub Pages settings unchanged.

Official Cloudflare documentation:

- [Direct Upload](https://developers.cloudflare.com/pages/get-started/direct-upload/)
- [Direct Upload in CI](https://developers.cloudflare.com/pages/how-to/use-direct-upload-with-continuous-integration/)
- [Custom domains](https://developers.cloudflare.com/pages/configuration/custom-domains/)
