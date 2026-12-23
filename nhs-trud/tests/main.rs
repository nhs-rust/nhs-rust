//! Integration tests, folded into one binary for build speed.

mod api;
mod client;
#[cfg(feature = "pgp")]
mod pgp;
mod properties;
#[cfg(feature = "unzip")]
mod unzip;
