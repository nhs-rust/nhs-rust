# Monorepo GitHub pages

Goal: publish Monorepo GitHub pages by using the monorepo git subtree to export a sibling read-only repo.

This project is a monorepo: `~/git/<organization>/<repo>`

This project contains a GitHub pages subproject: `~/git/<organization>/<repo>/<repo>.github.io`

The GitHub pages subproject uses:

- [GitHub Pages](https://pages.github.com/)
- [SvelteKit](https://svelte.dev/docs/kit/)
- [Lily Design System](https://github.com/LilyDesignSystem/lily-design-system)

## Publish

To publish the GitHub pages subproject, use git subtree to derive a sibling top-level read-only export project: `~/git/<organization>/<repo>.github.io`

Push the monorepo main branch first. Then run `make publish` even if only the
locale files or crate descriptions changed. The [publish script](../../bin/publish-pages)
pushes the subtree split to the `pages` remote with `--force-with-lease`.
The script stops before fetching if the site has staged, unstaged or
untracked changes. Ignored build output is safe to leave in place.

A changed split triggers the Pages workflow on push. When Git reports that the
split is already current, the script runs `gh workflow run deploy.yml` for
`nhs-rust/nhs-rust.github.io` on main. This needs a signed-in GitHub CLI with
permission to run the workflow. Custom remotes skip that step. The workflow
reads the public monorepo at build time to regenerate the site content.

## Maintenance

Always maintain the GitHub pages subproject: `~/git/<organization>/<repo>/<repo>.github.io`

To maintain the sibling top-level read-only export project, always use git subtree; never work directly in: `~/git/<organization>/<repo>.github.io`
