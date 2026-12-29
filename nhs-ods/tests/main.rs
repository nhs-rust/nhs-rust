//! Integration tests, folded into one binary for build speed.

mod acceptance;
mod current_export;
#[cfg(feature = "fhir")]
mod fhir;
mod networks;
#[cfg(feature = "ord")]
mod ord;
mod properties;
mod readers;
mod sites;

fn assert_json_round_trip<T>(value: &T)
where
    T: serde::Serialize + serde::de::DeserializeOwned + PartialEq + std::fmt::Debug,
{
    let json = serde_json::to_string(value).unwrap();
    assert_eq!(&serde_json::from_str::<T>(&json).unwrap(), value);
}
