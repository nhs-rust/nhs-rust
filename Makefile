# Publishing the website.
#
# nhs-rust.github.io/ is a git subtree, not a submodule or a separate
# checkout. `git subtree split` replays that directory's history as a
# standalone commit whose root is the site itself, which is the shape the
# pages repo needs; pushing it there fires that repo's deploy workflow.
# See spec/monorepo-github-pages/index.md.
#
# Publishing this way uses the pusher's own credentials, so there is no
# deploy key, no GitHub App secret, and no org-wide setting behind it.
#
# The deploy workflow regenerates the site's crates table and locale pages
# from the public monorepo, so push the monorepo (origin) before publishing.

PAGES_REMOTE := pages
PAGES_PREFIX := nhs-rust.github.io

.PHONY: publish github-pages ci-minimum-supported-rust-version test-benchmarks test-coverage smoke test-changed ci-fast test-ci-local install-hooks container-build container-test

publish:
	@git diff --quiet --ignore-submodules HEAD -- $(PAGES_PREFIX) \
		|| { echo "error: uncommitted changes in $(PAGES_PREFIX); commit them first"; exit 1; }
	git fetch $(PAGES_REMOTE)
	git push $(PAGES_REMOTE) \
		"$$(git subtree split -q --prefix=$(PAGES_PREFIX))":refs/heads/main \
		--force-with-lease

# The plain `git subtree push` porcelain: the same split-and-push as
# `publish`, without its dirty-tree guard or --force-with-lease (a
# `git subtree push` refuses non-fast-forwards outright). Prefer `publish`.
github-pages:
	bin/make-github-pages

# Rust checks. Each target delegates to a script in bin/.

# Check with Rust N-2 (the MSRV) and N-1.
ci-minimum-supported-rust-version:
	bin/make-ci-minimum-supported-rust-version

# Run the criterion benchmarks.
test-benchmarks:
	bin/test-benchmarks

# Measure test coverage with cargo-llvm-cov.
test-coverage:
	bin/test-coverage

# Fast local smoke checks (default local CI tier).
smoke:
	bin/ci-local --smoke

# Run smoke checks scoped to changed files only.
test-changed:
	bin/ci-local --changed

# Run full workspace checks matching CI without MSRV/site build.
ci-fast:
	bin/ci-local --fast

# Run self-tests for local CI scripts and pre-push deduplication.
test-ci-local:
	bin/test-ci-local

# Install versioned git hooks from .githooks/.
install-hooks:
	bin/install-hooks

# Build the OCI container image for the nhs command (Podman first, Docker fallback).
container-build:
	bin/container build

# Build and smoke-test the OCI container image for the nhs command.
container-test: container-build
	bin/container test
