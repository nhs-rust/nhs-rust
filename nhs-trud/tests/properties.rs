use nhs_trud::{Client, Error, parse_releases, redact_url};
use proptest::prelude::*;

proptest! {
    #[test]
    fn api_keys_are_redacted_in_urls_debug_and_errors(
        key in "[a-zA-Z0-9_-]{8,24}",
        item in 1..10_000u32,
    ) {
        prop_assume!(
            !["https", "example", "test", "keys", "items", "releases", "apiVersion", "httpStatus", "message"]
                .iter()
                .any(|reserved| key.contains(reserved))
        );
        let url = format!("https://example.test/trud/api/v1/keys/{key}/items/{item}/releases");
        let redacted = redact_url(&url);
        prop_assert!(!redacted.contains(&key));
        prop_assert!(redacted.contains("/keys/***/items/"));

        let client = Client::with_base_url(&key, format!("https://example.test/keys/{key}"));
        let debug = format!("{client:?}");
        prop_assert!(!debug.contains(&key));

        let err_json = format!(r#"{{"apiVersion":"1","httpStatus":400,"message":"bad key {key}"}}"#);
        let err = parse_releases(&err_json, Some(&key)).unwrap_err();
        let err_text = format!("{err} {err:?}");
        prop_assert!(!err_text.contains(&key));
    }

    #[test]
    fn unsafe_archive_names_fail_before_network_io(
        prefix in prop::sample::select(vec!["../", "./", "/", "\\", ".hidden_", "sub/", "sub\\", "C:"]),
        stem in "[a-zA-Z0-9]{1,12}",
    ) {
        let client = Client::new("k3y");
        let mut release = parse_releases(
            include_str!("fixtures/releases-ok.json"),
            None,
        )
        .unwrap()
        .releases
        .remove(0);
        release.archive_file_name = format!("{prefix}{stem}.zip");
        let dir = tempfile::tempdir().unwrap();
        let res = client.download(&release, dir.path());
        prop_assert!(matches!(res, Err(Error::UnsafeFileName(_))));
    }
}
