# Test coverage

Status: in force since 2026-12-22, from the [audit](https://github.com/nhs-rust/nhs-rust/blob/c45e382/docs/audits/2026-12-22.md). The target is met.

## Target

At least 99% of lines across the workspace, with all features on. On 2026-12-22 it rose from 95.50% to 99.60% (1,760 of 1,767 lines).

## How it is measured

- `make test-coverage`, which runs `cargo llvm-cov` over unit and integration tests. Doctests do not count.
- It needs rustup's `cargo`: Homebrew's has no `llvm-profdata`.
- Compiler caches such as `kache` must be off, because they can count files twice.

## Rules

- Hosted CI fails below the target (`COVERAGE_MIN=99 bin/test-coverage`).
- Do not exclude code to reach the target, except code that cannot run. Give the reason beside the exclusion.
- Test tables of codes, such as the ODS prescribing settings, against every entry. A wrong entry causes no other failure.
- Every fixed bug has a test that fails without the fix.
- Fixtures stay synthetic.
