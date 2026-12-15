//! OpenPGP detached signature verification for TRUD checksum files.

use crate::Error;
use ::pgp::composed::{Deserializable, DetachedSignature, SignedPublicKey, SignedPublicSubKey};
use ::pgp::packet::SignatureType;
use std::io::Cursor;

fn is_signing_subkey(subkey: &SignedPublicSubKey) -> bool {
    !subkey
        .signatures
        .iter()
        .any(|s| s.typ() == Some(SignatureType::SubkeyRevocation))
        && subkey.signatures.iter().any(|s| s.key_flags().sign())
}

/// Verify a detached OpenPGP `signature` over `data` using `public_key`.
///
/// Both `signature` (`.asc` / `.sig`) and `public_key` (`.pgp` / `.asc`) may be
/// ASCII-armored or binary OpenPGP packets. Self-signatures and subkey bindings
/// on the public key are verified, revoked keys and non-signing or revoked
/// subkeys are rejected, and signatures made by either the primary key or a
/// bound signing subkey are accepted.
pub fn verify_pgp_signature(data: &[u8], signature: &[u8], public_key: &[u8]) -> Result<(), Error> {
    let (cert, _) = SignedPublicKey::from_reader_single(Cursor::new(public_key))?;
    cert.verify_bindings()?;
    if !cert.details.revocation_signatures.is_empty() {
        return Err(Error::Pgp(::pgp::errors::Error::Message {
            message: "public key is revoked".to_owned(),
            backtrace: None,
        }));
    }
    let (sig, _) = DetachedSignature::from_reader_single(Cursor::new(signature))?;
    match sig.verify(&cert, data) {
        Ok(()) => Ok(()),
        Err(err) => {
            if cert
                .public_subkeys
                .iter()
                .filter(|subkey| is_signing_subkey(subkey))
                .any(|subkey| sig.verify(subkey, data).is_ok())
            {
                Ok(())
            } else {
                Err(Error::Pgp(err))
            }
        }
    }
}
