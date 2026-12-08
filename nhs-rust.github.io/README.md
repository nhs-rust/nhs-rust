# nhs-rust.github.io

Source for the [nhs-rust](https://github.com/nhs-rust) organization's GitHub
Pages site, https://nhs-rust.github.io/: a landing page for the
[`nhs-rust`](https://github.com/nhs-rust/nhs-rust) Rust workspace (UK NHS
crates, starting with `nhs-dmd` for the NHS Dictionary of Medicines and
Devices), plus every translated locale under `/locales/<code>/`.

> [!NOTE]
> **If you're reading this on the standalone
> [`nhs-rust/nhs-rust.github.io`](https://github.com/nhs-rust/nhs-rust.github.io)
> repo (or a local clone of it):** that repo is a read-only export, derived
> with `git subtree` from this directory in the monorepo; see
> `spec/monorepo-github-pages/index.md` there. Never commit to it directly;
> changes belong in
> [`nhs-rust/nhs-rust`](https://github.com/nhs-rust/nhs-rust)'s
> `nhs-rust.github.io/`, published from there via `make publish`.

Built with:

- [SvelteKit](https://svelte.dev/docs/kit) + Svelte 5, statically prerendered
  via [`@sveltejs/adapter-static`](https://svelte.dev/docs/kit/adapter-static)
- [Lily Design System](https://lilydesignsystem.github.io/) (Svelte 5
  editions): layout components from `@lilydesignsystem/svelte-headless`,
  and the header's `@lilydesignsystem/svelte-picker-bar` (theme, locale,
  text size, share); see [`THIRD_PARTY_NOTICES.md`](THIRD_PARTY_NOTICES.md)
- [marked](https://marked.js.org/) to render the locale markdown at build time

## Content

`scripts/gen-content.js` reads the monorepo (the parent directory locally,
`.monorepo` in CI) and writes `src/lib/generated/`:

- `crates.json` from the Cargo manifests
- `content.json` from `locales/<code>/index.md` and
  `locales/<code>/topics/<slug>/index.md`, each with its `.locale-peer-id`

Routes:

- `/`: the canonical English home page, with crates and every locale
- `/locales/<code>/`: a locale's home page
- `/locales/<code>/topics/<slug>/`: a topic; slugs are per locale
- `/sitemap.xml` and `/locales/<code>/sitemap.xml`

UI chrome strings are in `src/lib/i18n.ts`; locale labels are in
`src/lib/locales.ts`. The locale picker goes to "this page, in that locale"
by matching `.locale-peer-id`.

## Develop

```sh
pnpm install
pnpm run dev
```

## Build

```sh
pnpm run build   # static output in build/
pnpm run preview
```

## Deploy

Pushing to `main` of the pages repo runs
[`.github/workflows/deploy.yml`](.github/workflows/deploy.yml), which builds
the site and publishes `build/` to GitHub Pages via `actions/deploy-pages`.
The pages repo's Pages source must be set to "GitHub Actions" in Settings →
Pages.

## License

Site source is licensed [Apache-2.0](LICENSE). The parent
[`nhs-rust/nhs-rust`](https://github.com/nhs-rust/nhs-rust) repo is licensed
`MIT OR Apache-2.0 OR GPL-2.0 OR GPL-3.0 OR BSD-3-Clause`. The Lily Design
System npm dependencies are separately licensed; see
[`THIRD_PARTY_NOTICES.md`](THIRD_PARTY_NOTICES.md).
