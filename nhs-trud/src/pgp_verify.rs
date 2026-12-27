//! OpenPGP detached signature verification for TRUD checksum files.

use crate::Error;
use ::pgp::composed::{Deserializable, DetachedSignature, SignedPublicKey};
use ::pgp::packet::{KeyFlags, Signature, SignatureType, SubpacketData};
use ::pgp::types::{ExpirationDuration, KeyDetails, Timestamp};
use std::io::Cursor;

/// Verify a detached OpenPGP `signature` over `data` using `public_key`.
///
/// Both `signature` (`.asc` / `.sig`) and `public_key` (`.pgp` / `.asc`) may be
/// ASCII-armored or binary OpenPGP packets. The signature may be made by the
/// primary key or by a signing subkey bound to it.
///
/// These are rejected:
///
/// - keys whose self-signatures or subkey bindings do not verify
/// - revoked keys and subkeys
/// - keys and subkeys that are not marked for signing (a primary key that
///   states no key flags at all is accepted)
/// - signatures dated before the key was created, or after it or its primary
///   key expired
/// - signatures that have themselves expired
///
/// A signature made while its key was valid is still accepted after the key
/// expires, so old releases can be checked. The date comes from the signer.
pub fn verify_pgp_signature(data: &[u8], signature: &[u8], public_key: &[u8]) -> Result<(), Error> {
    let (cert, _) =
        SignedPublicKey::from_reader_single(Cursor::new(public_key)).map_err(pgp_error)?;
    cert.verify_bindings().map_err(pgp_error)?;
    if !cert.details.revocation_signatures.is_empty() {
        return Err(rejected("public key is revoked"));
    }
    let (sig, _) =
        DetachedSignature::from_reader_single(Cursor::new(signature)).map_err(pgp_error)?;

    let users = cert.details.users.iter().flat_map(|user| &user.signatures);
    let primary = newest(
        cert.details
            .direct_signatures
            .iter()
            .chain(users)
            .filter(|s| s.typ() != Some(SignatureType::CertRevocation)),
    )
    .ok_or_else(|| rejected("public key has no valid self-signature"))?;

    if let Err(not_primary) = sig.verify(&cert, data) {
        let subkey = cert
            .public_subkeys
            .iter()
            .find(|subkey| sig.verify(*subkey, data).is_ok())
            .ok_or_else(|| pgp_error(not_primary))?;
        let has_type = |s: &Signature, typ| s.typ() == Some(typ);
        if (subkey.signatures.iter()).any(|s| has_type(s, SignatureType::SubkeyRevocation)) {
            return Err(rejected("subkey is revoked"));
        }
        let binding = newest(
            (subkey.signatures.iter()).filter(|s| has_type(s, SignatureType::SubkeyBinding)),
        )
        .ok_or_else(|| rejected("subkey has no valid binding"))?;
        if !binding.key_flags().sign() {
            return Err(rejected("subkey is not a signing key"));
        }
        check_dates(&sig.signature, subkey, binding)?;
    } else if stated_flags(primary).is_some_and(|flags| !flags.sign()) {
        return Err(rejected("primary key is not a signing key"));
    }
    check_dates(&sig.signature, &cert, primary)
}

fn rejected(message: &str) -> Error {
    Error::Pgp(message.to_owned().into())
}

// Not a `From` impl, which would make `pgp` part of the public API.
fn pgp_error(error: ::pgp::errors::Error) -> Error {
    Error::Pgp(Box::new(error))
}

/// The latest self-signature that has not expired. It replaces earlier ones.
fn newest<'a>(signatures: impl Iterator<Item = &'a Signature>) -> Option<&'a Signature> {
    signatures
        .filter(|s| !has_expired(s))
        .max_by_key(|s| s.created())
}

/// The key flags, or `None` if the self-signature does not state any.
fn stated_flags(signature: &Signature) -> Option<&KeyFlags> {
    signature
        .config()?
        .hashed_subpackets()
        .find_map(|p| match &p.data {
            SubpacketData::KeyFlags(flags) => Some(flags),
            _ => None,
        })
}

/// Check that `signature` was made while `key` was valid, and is still valid itself.
fn check_dates(
    signature: &Signature,
    key: &impl KeyDetails,
    self_signature: &Signature,
) -> Result<(), Error> {
    let made = signature
        .created()
        .ok_or_else(|| rejected("signature has no creation time"))?;
    if made < key.created_at() {
        return Err(rejected("signature was made before its key"));
    }
    if is_past(key.created_at(), self_signature.key_expiration_time(), made) {
        return Err(rejected("key had expired when the signature was made"));
    }
    if has_expired(signature) {
        return Err(rejected("signature has expired"));
    }
    Ok(())
}

fn has_expired(signature: &Signature) -> bool {
    signature.created().is_some_and(|created| {
        is_past(
            created,
            signature.signature_expiration_time(),
            Timestamp::now(),
        )
    })
}

fn is_past(start: Timestamp, lifetime: Option<ExpirationDuration>, now: Timestamp) -> bool {
    lifetime
        .and_then(ExpirationDuration::as_secs)
        .is_some_and(|secs| {
            u64::from(now.as_secs()) >= u64::from(start.as_secs()) + u64::from(secs)
        })
}
