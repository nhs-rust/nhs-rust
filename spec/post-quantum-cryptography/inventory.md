# Cryptography inventory

This project's rows for [the guidance](index.md), measured on 2026-12-24. No cryptographer or security officer has reviewed it, and it is not a claim that anything here is safe against a quantum computer.

## Summary

- Only `nhs-trud` opens connections or checks signatures. The other crates read local files.
- `nhs-trud` offers the hybrid key exchange `X25519MLKEM768` first. A test reads this from the client's first TLS message (`nhs-trud/tests/tls.rs`).
- **TRUD's server does not use it.** It accepts TLS 1.2 at most, with the classical curve P-256. Nothing in this repository can change that.

## Uses

"At risk" is risk from a quantum computer only. The owner on this side is the maintainer.

| Use | Algorithm seen | At risk | Other end |
|---|---|---|---|
| `nhs-trud` to `isd.digital.nhs.uk` (TRUD) | Offered: TLS 1.3 with `X25519MLKEM768`. Used: TLS 1.2, ECDHE with P-256 | **Key exchange, now** | NHS England |
| `nhs-trud` checking TRUD's PGP signatures (feature `pgp`) | Whatever TRUD's key uses; not yet seen, see `tasks.md` | Later | NHS England |
| `nhs-trud` checking archives | SHA-256; and MD5 or SHA-1 in TRUD's signed checksum file, which are weak without a quantum computer too | No | NHS England |
| Downloading ODS exports from `www.odsdatasearchandexport.nhs.uk` by hand | TLS 1.2, P-256 | Key exchange, now, for public data | NHS England |
| Downloading prescribing data from `opendata.nhsbsa.net` by hand | Server accepts `X25519MLKEM768` | No, if the browser offers it | NHSBSA |
| `nhs-fake` random numbers | Its own repeatable generator, which protects nothing | No | |
| Git over SSH to GitHub, GitLab and Codefloe | `mlkem768x25519-sha256`; Ed25519 host keys | Key exchange no; host keys later | Each host |
| HTTPS to GitLab, Codefloe, crates.io, npm and the website | Server accepts `X25519MLKEM768` | No, if the client offers it | Each host |
| HTTPS to `github.com` and `api.github.com` | `X25519`; the hybrid alone is refused | **Key exchange, now** | GitHub |
| Signing commits | SSH signature, Ed25519 | Later | Anyone who verifies |
| Signing the apt repository | OpenPGP Ed25519 (`82BF111F447042D14B08AF68D2724C1A0E3153FD`); SHA-256 and SHA-512 package hashes | Signing later; hashes no | Debian and Ubuntu `apt` |
| Release attestations and `SHA256SUMS` | GitHub's signing; SHA-256 | Signing later; hashes no | GitHub |

There is no database, sign-in, token, password, or encrypted storage.

### What a recorded TRUD connection would give away

The account's API key, which is in every TRUD URL, and which items were downloaded. The archives hold licensed reference data, not patient data. A key can be replaced, so replace it if it must stay secret for years. Browsers and other programs that use TRUD are affected in the same way.

## Cryptographic dependencies

`bin/check-crypto` lists every package that the workspace builds, on any platform and with every feature. It fails when one with a known cryptographic name is missing from this table, or when `ring` is built. It knows names, not behaviour, so a new dependency still needs a person to look at it.

`ring` is in `Cargo.lock` as an optional dependency of `rustls-webpki`. It is not built.

| Package | Why it is here |
|---|---|
| `rustls`, `rustls-webpki`, `rustls-pki-types`, `webpki-roots`, `untrusted` | TLS and certificates, through `ureq` |
| `aws-lc-rs`, `aws-lc-sys` | The cryptography that `rustls` uses, including ML-KEM |
| `sha2`, `sha1`, `md-5`, `digest` | Checking downloads |
| `pgp` | Checking TRUD's signatures. It brings in every package in the next four rows, most of them unused here |
| `rsa`, `dsa`, `ecdsa`, `ed25519`, `ed25519-dalek`, `ed448`, `ed448-goldilocks`, `signature`, `rfc6979` | Signature algorithms |
| `curve25519-dalek`, `curve25519-dalek-derive`, `x25519-dalek`, `x448`, `elliptic-curve`, `k256`, `p256`, `p384`, `p521`, `bp256`, `bp384`, `primefield`, `primeorder`, `ff`, `group`, `wnaf`, `hash2curve`, `fiat-crypto`, `crypto-bigint`, `crypto-primes` | Curves and arithmetic |
| `aead`, `aes`, `aes-gcm`, `aes-kw`, `blowfish`, `camellia`, `cast5`, `cfb-mode`, `cipher`, `cmac`, `ctr`, `dbl`, `des`, `eax`, `ghash`, `idea`, `ocb3`, `polyval`, `twofish`, `universal-hash`, `block-padding` | Ciphers |
| `argon2`, `blake2`, `hkdf`, `hmac`, `keccak`, `ripemd`, `sha1-checked`, `sha3`, `shake`, `pkcs8`, `sec1`, `spki`, `crypto-common` | Hashes, key derivation and key formats |
| `subtle`, `cmov`, `ctutils`, `zeroize`, `zeroize_derive` | Comparing in constant time, and wiping memory |
| `getrandom`, `rand`, `rand_core`, `rand_xorshift`, `chacha20` | Random numbers in `pgp`, CLI temporary file names and tests |

## How the connections were measured

From one macOS machine and one network, with OpenSSL 4.1.1 and OpenSSH 10.6. The first command shows whether a server accepts the hybrid. The second shows what TRUD uses instead.

```sh
openssl s_client -connect gitlab.com:443 -tls1_3 -groups X25519MLKEM768 </dev/null 2>&1 | grep 'TLS1.3 group'
openssl s_client -connect isd.digital.nhs.uk:443 </dev/null 2>&1 | grep -E 'Peer Temp Key|Cipher is'
ssh -v -o BatchMode=yes git@github.com exit 2>&1 | grep 'kex: algorithm'
```

`ureq` does not tell its caller which key exchange was used, so `nhs-trud` cannot report it.

## Review

On 2026-12-29, after updating `ureq` to 3.6.1, the local ClientHello test
still observed the preferred hybrid group. `bin/check-crypto` matched all
85 packages and confirmed that `ring` was absent from the build. The
server observations above are from 2026-12-24.

By 2027-12-24, and when `ureq`, `rustls`, `pgp` or TRUD's server changes.
