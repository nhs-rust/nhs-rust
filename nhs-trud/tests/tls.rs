//! Which TLS key exchange the client offers.

use nhs_trud::Client;
use std::io::Read;
use std::net::TcpListener;

/// The hybrid group X25519MLKEM768, by its number in IANA's TLS registry.
const X25519MLKEM768: u16 = 0x11ec;
const SUPPORTED_GROUPS: u16 = 10;
const KEY_SHARE: u16 = 51;

/// Split the next `n` bytes off the front of `bytes`.
fn take<'a>(bytes: &mut &'a [u8], n: usize) -> &'a [u8] {
    let (head, rest) = bytes.split_at(n);
    *bytes = rest;
    head
}

fn take_u16(bytes: &mut &[u8]) -> u16 {
    u16::from_be_bytes(take(bytes, 2).try_into().unwrap())
}

/// The body of one extension in a TLS ClientHello handshake message.
fn extension(mut hello: &[u8], wanted: u16) -> &[u8] {
    let hello = &mut hello;
    take(hello, 1 + 3 + 2 + 32); // type, length, version, random
    let session_id = take(hello, 1)[0];
    take(hello, session_id.into());
    let cipher_suites = take_u16(hello);
    take(hello, cipher_suites.into());
    let compression = take(hello, 1)[0];
    take(hello, compression.into());
    take_u16(hello); // length of all extensions
    loop {
        let found = take_u16(hello);
        let length = take_u16(hello);
        let body = take(hello, length.into());
        if found == wanted {
            return body;
        }
    }
}

/// See `spec/post-quantum-cryptography/inventory.md`. A dependency that selects
/// `ring`, or turns off `prefer-post-quantum`, would remove the hybrid group
/// without an error.
#[test]
fn the_client_prefers_a_post_quantum_hybrid_key_exchange() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let base = format!("https://{}", listener.local_addr().unwrap());
    let server = std::thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        let mut header = [0; 5];
        stream.read_exact(&mut header).unwrap();
        let mut hello = vec![0; u16::from_be_bytes([header[3], header[4]]).into()];
        stream.read_exact(&mut hello).unwrap();
        hello
    });
    assert!(Client::with_base_url("k3y", base).releases(24).is_err());
    let hello = server.join().unwrap();
    for wanted in [SUPPORTED_GROUPS, KEY_SHARE] {
        // Both start with the length of their list, then the preferred group.
        let mut body = extension(&hello, wanted);
        take_u16(&mut body);
        assert_eq!(take_u16(&mut body), X25519MLKEM768, "extension {wanted}");
    }
}
