//! Which OpenPGP keys and signatures are accepted.

use crate::api::{release_for, serve};
use nhs_trud::{Client, Error, Limits, Release, verify_pgp_signature};
use pgp::composed::{
    KeyType, SecretKeyParamsBuilder, SignedPublicKey, SignedSecretKey, SubkeyParamsBuilder,
};
use pgp::packet::{KeyFlags, Signature, SignatureConfig, SignatureType, Subpacket, SubpacketData};
use pgp::ser::Serialize;
use pgp::types::{ExpirationDuration, KeyDetails, Password, SigningKey, Tag, Timestamp};
use std::num::NonZero;

const DATA: &[u8] = b"signed data";
const DAY: u32 = 24 * 60 * 60;
/// 2020-01-01T00:00:00Z.
const CREATED: u32 = 1_577_836_800;

fn secret_key() -> SignedSecretKey {
    SecretKeyParamsBuilder::default()
        .key_type(KeyType::Ed25519Legacy)
        .can_certify(true)
        .can_sign(true)
        .created_at(Timestamp::from_secs(CREATED))
        .primary_user_id("TRUD Test <trud@example.test>".to_owned())
        .subkey(
            SubkeyParamsBuilder::default()
                .key_type(KeyType::Ed25519Legacy)
                .can_sign(true)
                .created_at(Timestamp::from_secs(CREATED))
                .build()
                .unwrap(),
        )
        .build()
        .unwrap()
        .generate(&mut rand::rng())
        .unwrap()
}

fn seconds(n: u32) -> ExpirationDuration {
    ExpirationDuration::from_secs(NonZero::new(n).unwrap())
}

fn expires(days: u32) -> SubpacketData {
    SubpacketData::KeyExpirationTime(seconds(days * DAY))
}

fn flags(sign: bool) -> SubpacketData {
    let mut flags = KeyFlags::default();
    flags.set_certify(true);
    flags.set_sign(sign);
    SubpacketData::KeyFlags(flags)
}

/// A signature configuration dated `day` days after the key was created.
fn config(
    key: &impl SigningKey,
    typ: SignatureType,
    day: u32,
    extra: Vec<SubpacketData>,
) -> SignatureConfig {
    let mut config = SignatureConfig::from_key(&mut rand::rng(), key, typ).unwrap();
    let mut data = vec![
        SubpacketData::SignatureCreationTime(Timestamp::from_secs(CREATED + day * DAY)),
        SubpacketData::IssuerFingerprint(key.fingerprint()),
    ];
    data.extend(extra);
    config.hashed_subpackets = data
        .into_iter()
        .map(|d| Subpacket::regular(d).unwrap())
        .collect();
    config
}

/// A user ID self-signature on the primary key.
fn certify(sec: &SignedSecretKey, day: u32, extra: Vec<SubpacketData>) -> Signature {
    config(&sec.primary_key, SignatureType::CertPositive, day, extra)
        .sign_certification(
            &sec.primary_key,
            sec.primary_key.public_key(),
            &Password::empty(),
            Tag::UserId,
            &sec.details.users[0].id,
        )
        .unwrap()
}

/// A binding signature on the signing subkey.
fn bind_subkey(sec: &SignedSecretKey, day: u32, mut extra: Vec<SubpacketData>) -> Signature {
    let subkey = &sec.secret_subkeys[0].key;
    let primary = &sec.primary_key;
    let back = config(subkey, SignatureType::KeyBinding, day, vec![])
        .sign_primary_key_binding(
            subkey,
            subkey.public_key(),
            &Password::empty(),
            primary.public_key(),
        )
        .unwrap();
    extra.push(SubpacketData::EmbeddedSignature(Box::new(back)));
    config(primary, SignatureType::SubkeyBinding, day, extra)
        .sign_subkey_binding(
            primary,
            primary.public_key(),
            &Password::empty(),
            subkey.public_key(),
        )
        .unwrap()
}

fn public_key(
    sec: &SignedSecretKey,
    primary: Vec<Signature>,
    subkey: Vec<Signature>,
) -> SignedPublicKey {
    let mut cert = sec.to_public_key();
    cert.details.users[0].signatures = primary;
    cert.public_subkeys[0].signatures = subkey;
    cert
}

fn sign(key: &impl SigningKey, day: u32, extra: Vec<SubpacketData>) -> Vec<u8> {
    let signature = config(key, SignatureType::Binary, day, extra)
        .sign(key, &Password::empty(), DATA)
        .unwrap();
    pgp::composed::DetachedSignature::new(signature)
        .to_bytes()
        .unwrap()
}

/// `Ok`, or the reason for the rejection.
fn verify(signature: &[u8], cert: &SignedPublicKey) -> Result<(), String> {
    match verify_pgp_signature(DATA, signature, &cert.to_bytes().unwrap()) {
        Ok(()) => Ok(()),
        Err(Error::Pgp(reason)) => Err(reason.to_string()),
        Err(other) => panic!("{other:?}"),
    }
}

#[track_caller]
fn assert_rejected(signature: &[u8], cert: &SignedPublicKey, reason: &str) {
    let error = verify(signature, cert).unwrap_err();
    assert!(error.contains(reason), "{error}");
}

#[test]
fn signatures_must_be_made_while_the_primary_key_is_valid() {
    let sec = secret_key();
    let cert = public_key(
        &sec,
        vec![certify(&sec, 0, vec![flags(true), expires(100)])],
        vec![bind_subkey(&sec, 0, vec![flags(true)])],
    );
    let subkey = &sec.secret_subkeys[0].key;
    for day in [0, 50, 99] {
        verify(&sign(&sec.primary_key, day, vec![]), &cert).unwrap();
        verify(&sign(subkey, day, vec![]), &cert).unwrap();
    }
    for day in [100, 1000] {
        // A subkey is no longer valid once its primary key has expired.
        assert_rejected(&sign(&sec.primary_key, day, vec![]), &cert, "expired");
        assert_rejected(&sign(subkey, day, vec![]), &cert, "expired");
    }
}

#[test]
fn signatures_must_be_made_while_the_subkey_is_valid() {
    let sec = secret_key();
    let cert = public_key(
        &sec,
        vec![certify(&sec, 0, vec![flags(true)])],
        vec![bind_subkey(&sec, 0, vec![flags(true), expires(100)])],
    );
    let subkey = &sec.secret_subkeys[0].key;
    verify(&sign(subkey, 99, vec![]), &cert).unwrap();
    assert_rejected(&sign(subkey, 100, vec![]), &cert, "expired");
    verify(&sign(&sec.primary_key, 100, vec![]), &cert).unwrap();
}

#[test]
fn signatures_cannot_be_older_than_the_key() {
    let sec = secret_key();
    let cert = sec.to_public_key();
    let mut early =
        SignatureConfig::from_key(&mut rand::rng(), &sec.primary_key, SignatureType::Binary)
            .unwrap();
    early.hashed_subpackets = [
        SubpacketData::SignatureCreationTime(Timestamp::from_secs(CREATED - 1)),
        SubpacketData::IssuerFingerprint(sec.primary_key.fingerprint()),
    ]
    .into_iter()
    .map(|d| Subpacket::regular(d).unwrap())
    .collect();
    let early = early
        .sign(&sec.primary_key, &Password::empty(), DATA)
        .unwrap();
    let early = pgp::composed::DetachedSignature::new(early)
        .to_bytes()
        .unwrap();
    assert_rejected(&early, &cert, "before");
}

#[test]
fn a_key_that_may_only_certify_cannot_sign_data() {
    let sec = secret_key();
    let signing_subkey = || vec![bind_subkey(&sec, 0, vec![flags(true)])];
    let certify_only = public_key(
        &sec,
        vec![certify(&sec, 0, vec![flags(false)])],
        signing_subkey(),
    );
    let by_primary = sign(&sec.primary_key, 1, vec![]);
    assert_rejected(&by_primary, &certify_only, "not a signing key");
    verify(&sign(&sec.secret_subkeys[0].key, 1, vec![]), &certify_only).unwrap();

    // Old primary keys may state no flags at all.
    let no_flags = public_key(&sec, vec![certify(&sec, 0, vec![])], signing_subkey());
    verify(&by_primary, &no_flags).unwrap();
}

#[test]
fn the_newest_self_signature_decides() {
    let sec = secret_key();
    let subkey = vec![bind_subkey(&sec, 0, vec![flags(true)])];
    let old = certify(&sec, 0, vec![flags(true), expires(100)]);
    let extended = certify(&sec, 90, vec![flags(true), expires(200)]);
    let shortened = certify(&sec, 95, vec![flags(true), expires(120)]);
    let on_day_150 = sign(&sec.primary_key, 150, vec![]);
    for signatures in [
        vec![old.clone(), extended.clone()],
        vec![extended.clone(), old.clone()],
    ] {
        let cert = public_key(&sec, signatures, subkey.clone());
        verify(&on_day_150, &cert).unwrap();
    }
    let cert = public_key(&sec, vec![extended, shortened, old], subkey.clone());
    assert_rejected(&on_day_150, &cert, "expired");

    // A self-signature on the key itself counts as well as one on a user ID.
    let mut cert = public_key(&sec, vec![certify(&sec, 0, vec![flags(true)])], subkey);
    let direct = config(
        &sec.primary_key,
        SignatureType::Key,
        10,
        vec![flags(true), expires(100)],
    )
    .sign_key(
        &sec.primary_key,
        &Password::empty(),
        sec.primary_key.public_key(),
    )
    .unwrap();
    cert.details.direct_signatures.push(direct);
    assert_rejected(&on_day_150, &cert, "expired");
}

#[test]
fn expired_signatures_are_rejected() {
    let sec = secret_key();
    let cert = sec.to_public_key();
    let lasting = |days: u32| vec![SubpacketData::SignatureExpirationTime(seconds(days * DAY))];
    assert_rejected(
        &sign(&sec.primary_key, 1, lasting(1)),
        &cert,
        "signature has expired",
    );
    verify(&sign(&sec.primary_key, 1, lasting(36_500)), &cert).unwrap();
}

const ARCHIVE: &[u8] = b"abc";
const MD5: &str = "<MD5>kAFQmDzST7DWlj99KOF/cg==</MD5>";
const SHA1: &str = "<SHA1>qZk+NkcGgWq6PiVxeFDCbJzQ2J0=</SHA1>";

/// A checksum file as Microsoft's FCIV writes it.
fn fciv(name: &str, hashes: &str) -> String {
    format!(
        "\u{feff}<?xml version=\"1.0\" encoding=\"utf-8\"?>\r\n<FCIV>\r\n<FILE_ENTRY><name>{name}</name>{hashes}</FILE_ENTRY>\r\n</FCIV>\r\n"
    )
}

/// A release of `a.zip` whose checksum file is `checksum`, correctly signed.
fn signed_release(checksum: &str) -> (Client, Release, Vec<u8>) {
    signed_archive(checksum, ARCHIVE)
}

fn signed_archive(checksum: &str, archive: &[u8]) -> (Client, Release, Vec<u8>) {
    let sec = secret_key();
    let public_key = sec.to_public_key().to_bytes().unwrap();
    let signature = config(&sec.primary_key, SignatureType::Binary, 1, vec![])
        .sign(&sec.primary_key, &Password::empty(), checksum.as_bytes())
        .unwrap();
    let signature = pgp::composed::DetachedSignature::new(signature)
        .to_bytes()
        .unwrap();
    let (base, _) = serve(vec![
        (
            "/download/api/v1/keys/k3y/content/items/24/a.zip".into(),
            200,
            archive.to_vec(),
        ),
        ("/checksum".into(), 200, checksum.as_bytes().to_vec()),
        ("/signature".into(), 200, signature),
        ("/key".into(), 200, public_key.clone()),
    ]);
    let mut release = release_for(&base, "a.zip", archive);
    release.checksum_file_url = Some(format!("{base}/checksum"));
    release.checksum_file_size_bytes = None;
    release.signature_file_url = Some(format!("{base}/signature"));
    release.signature_file_size_bytes = None;
    release.public_key_file_url = Some(format!("{base}/key"));
    release.public_key_file_size_bytes = None;
    (Client::with_base_url("k3y", base), release, public_key)
}

#[cfg(feature = "unzip")]
#[test]
fn example_checks_signed_archive_then_parses_the_weekly_files() {
    use crate::api::{DMD_COUNTS, dmd_archive, dmd_check};
    use base64::{Engine, engine::general_purpose::STANDARD};
    use sha1::{Digest, Sha1};

    let dir = tempfile::tempdir().unwrap();
    let archive = dmd_archive();
    let hash = STANDARD.encode(Sha1::digest(&archive));
    let checksum = fciv("a.zip", &format!("<SHA1>{hash}</SHA1>"));
    let (client, release, _) = signed_archive(&checksum, &archive);
    let file = dmd_check::download(&client, &release, dir.path()).unwrap();
    assert_eq!(dmd_check::archive(&file, dir.path()).unwrap(), DMD_COUNTS);

    // A cached archive still needs to match the signed checksum.
    let (client, wrong, _) = signed_archive(&fciv("a.zip", SHA1), &archive);
    let error = dmd_check::download(&client, &wrong, dir.path()).unwrap_err();
    assert!(matches!(
        error.downcast_ref::<Error>(),
        Some(Error::SignedChecksumMismatch { .. })
    ));
}

#[test]
fn the_archive_is_compared_with_the_signed_checksum_file() {
    let dir = tempfile::tempdir().unwrap();
    let archive = dir.path().join("a.zip");
    let tampered = dir.path().join("tampered.zip");
    std::fs::write(&archive, ARCHIVE).unwrap();
    std::fs::write(&tampered, b"abd").unwrap();

    for (name, hashes, algorithm) in [
        ("a.zip", MD5.to_owned(), "MD5"),
        ("a.zip", SHA1.to_owned(), "SHA-1"),
        (r"C:\releases\a.zip", format!("{MD5}{SHA1}"), "MD5"),
    ] {
        let (client, release, key) = signed_release(&fciv(name, &hashes));
        client.verify_archive_signature(&release, &archive).unwrap();
        client
            .verify_archive_signature_with_key(&release, &archive, &key)
            .unwrap();
        for result in [
            client.verify_archive_signature(&release, &tampered),
            client.verify_archive_signature_with_key(&release, &tampered, &key),
        ] {
            assert!(
                matches!(
                    &result,
                    Err(Error::SignedChecksumMismatch { file, algorithm: a })
                        if file == "a.zip" && *a == algorithm
                ),
                "{result:?}"
            );
        }
    }

    // Every hash must match, not just one.
    let wrong_sha1 = SHA1.replace("qZk", "AAA");
    let (client, release, _) = signed_release(&fciv("a.zip", &format!("{MD5}{wrong_sha1}")));
    assert!(matches!(
        client.verify_archive_signature(&release, &archive),
        Err(Error::SignedChecksumMismatch {
            algorithm: "SHA-1",
            ..
        })
    ));
}

#[test]
fn a_checksum_file_that_does_not_cover_the_archive_is_an_error() {
    let dir = tempfile::tempdir().unwrap();
    let archive = dir.path().join("a.zip");
    std::fs::write(&archive, ARCHIVE).unwrap();
    for (checksum, reason) in [
        (fciv("b.zip", MD5), "no entry"),
        (fciv("not-a.zip", MD5), "no entry"),
        ("<FCIV/>".to_owned(), "no entry"),
        (fciv("a.zip", ""), "no hash"),
        ("<FCIV><FILE_ENTRY></FCIV>".to_owned(), "not an FCIV"),
    ] {
        let (client, release, _) = signed_release(&checksum);
        let result = client.verify_archive_signature(&release, &archive);
        assert!(
            matches!(&result, Err(Error::ChecksumFile(m)) if m.contains(reason)),
            "{checksum}: {result:?}"
        );
    }
}

#[test]
fn metadata_files_have_a_size_limit() {
    let checksum = fciv("a.zip", MD5);
    let (client, release, key) = signed_release(&checksum);
    let mut limits = Limits::default();
    limits.max_metadata_bytes = checksum.len() as u64;
    let client = client.with_limits(limits);
    client
        .verify_checksum_signature_with_key(&release, &key)
        .unwrap();
    limits.max_metadata_bytes -= 1;
    let result = client
        .with_limits(limits)
        .verify_checksum_signature_with_key(&release, &key);
    assert!(
        matches!(&result, Err(Error::TooLarge { limit, .. }) if *limit == limits.max_metadata_bytes),
        "{result:?}"
    );
}

#[test]
fn keys_need_a_self_signature_that_has_not_expired() {
    let sec = secret_key();
    let good = || certify(&sec, 0, vec![flags(true)]);
    let bind = || bind_subkey(&sec, 0, vec![flags(true)]);
    let expired = || SubpacketData::SignatureExpirationTime(seconds(DAY));

    let cert = public_key(
        &sec,
        vec![certify(&sec, 0, vec![flags(true), expired()])],
        vec![bind()],
    );
    assert_rejected(
        &sign(&sec.primary_key, 0, vec![]),
        &cert,
        "no valid self-signature",
    );

    let binding = bind_subkey(&sec, 0, vec![flags(true), expired()]);
    let cert = public_key(&sec, vec![good()], vec![binding]);
    let by_subkey = sign(&sec.secret_subkeys[0].key, 0, vec![]);
    assert_rejected(&by_subkey, &cert, "subkey has no valid binding");
    // The primary key does not depend on the subkey.
    assert_eq!(verify(&sign(&sec.primary_key, 0, vec![]), &cert), Ok(()));
}

#[test]
fn signatures_need_a_creation_time() {
    let sec = secret_key();
    let cert = public_key(
        &sec,
        vec![certify(&sec, 0, vec![flags(true)])],
        vec![bind_subkey(&sec, 0, vec![flags(true)])],
    );
    let mut config = config(&sec.primary_key, SignatureType::Binary, 0, vec![]);
    config
        .hashed_subpackets
        .retain(|p| !matches!(p.data, SubpacketData::SignatureCreationTime(_)));
    let signature = config
        .sign(&sec.primary_key, &Password::empty(), DATA)
        .unwrap();
    let signature = pgp::composed::DetachedSignature::new(signature)
        .to_bytes()
        .unwrap();
    assert!(verify(&signature, &cert).is_err());
}

#[test]
fn a_checksum_file_that_is_cut_short_is_an_error() {
    let base = crate::client::serve_with(|mut stream| {
        use std::io::Write;
        stream
            .write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 100\r\n\r\n<FCIV>")
            .unwrap();
    });
    let mut release = release_for(&base, "a.zip", b"x");
    release.checksum_file_url = Some(format!("{base}/checksum"));
    release.signature_file_url = Some(format!("{base}/signature"));
    let result =
        Client::with_base_url("k3y", &base).verify_checksum_signature_with_key(&release, b"");
    assert!(matches!(result, Err(Error::Http(_))), "{result:?}");
}

#[test]
fn pgp_errors_keep_the_parse_cause() {
    let error = verify_pgp_signature(DATA, b"", b"").unwrap_err();
    assert!(
        std::error::Error::source(&error)
            .unwrap()
            .is::<pgp::errors::Error>()
    );
}
