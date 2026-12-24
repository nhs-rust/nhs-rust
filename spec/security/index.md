# Security

Status: in force since 2026-12-22, from the [audit](https://github.com/nhs-rust/nhs-rust/blob/c45e382/docs/audits/2026-12-22.md).

## Untrusted input

Treat every server response, archive, CSV file and XML file as untrusted, including those from NHS services.

- Every file is written inside the directory the caller gave. Archives containing symlinks are rejected.
- Downloads stop once they pass the size stated in the release. Responses with no stated size have a fixed limit.
- Extraction has a limit on total bytes, which callers can change.

## Network

- Every request has a connect timeout, a response header timeout, and a timeout for a body that stops arriving. There is no short overall limit, because archives are large.
- TLS offers a hybrid post-quantum key exchange first, and a test checks that. TRUD's server does not accept it yet; see the [cryptography inventory](../post-quantum-cryptography/inventory.md).
- A response that is not the expected JSON is reported with its HTTP status.

## Verifying downloads

- A file gets its final name only after its size and SHA-256 match.
- "Verified signature" may be claimed only when the signed checksum has been compared with the archive itself.
- Revoked keys, keys that may not sign, and expired signatures are rejected. So is a signature dated after its key expired. A signature dated before that is still accepted, so that old releases can be checked. The signer sets that date.
- TRUD's checksum file normally holds MD5 or SHA-1 hashes, so the signature check adds to the SHA-256 check and does not replace it.
- The docs recommend a pinned public key over the one TRUD serves.

## Secrets and personal data

- TRUD API keys never appear in `Debug` output or errors.
- NHS numbers never appear in `Debug` output or errors, including errors from Serde. `Display` shows the number, because the caller asked for it.

## Dependencies

- CI runs `cargo audit`, and nothing is ignored. An ignored advisory needs a written reason and a condition for removing it, in `.cargo/audit.toml`.
- CI runs `bin/check-crypto`: every cryptographic package has a row in the [cryptography inventory](../post-quantum-cryptography/inventory.md), and `ring` is not built.
- Workflows use only GitHub's own actions, except `pnpm/action-setup` in the website deploy. Each is pinned to a commit, with its version in a comment; `bin/ci-local` checks that. Dependabot opens a pull request a week to update them (`.github/dependabot.yml`).
- Dependabot alerts are on for both repositories, which also covers the website's packages.
- Public error types hold no types from packages that often make breaking releases (`quick-xml`, `pgp`, `zip`), so a security update to one of those is not a breaking release here.

## Reporting

- Vulnerabilities are reported privately, as `CONTRIBUTING.md` describes. Public files, including audits and tasks, name an unfixed vulnerability only by its ID.
- After a fix is released, publish a GitHub security advisory with the affected versions.
