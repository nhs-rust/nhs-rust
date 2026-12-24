//! Fake TRUD release lists.

use crate::Fake;
use crate::rng::Rng;
use nhs_core::Date;
use std::io::{self, Write};
use std::time::Duration;

const WEEK: Duration = Duration::from_secs(7 * 24 * 60 * 60);
/// The SHA-256 of [`Fake::TRUD_ARCHIVE`].
const ARCHIVE_SHA256: &str = "8739C76E681F900923B900C9DF0EF75CF421D39CABB54650C4B9AD19B6A76D85";

impl Fake {
    /// The most releases that [`Fake::write_trud_releases`] can write: ten years
    /// of weeks.
    pub const MAX_TRUD_RELEASES: usize = 520;

    /// The archive of every fake TRUD release: a ZIP file with nothing in it.
    /// Its size and SHA-256 are the ones in the release list.
    pub const TRUD_ARCHIVE: &'static [u8] = b"PK\x05\x06\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0";

    /// Write a list of `count` weekly dm+d releases, newest first, as the JSON
    /// that the TRUD API answers with. `nhs-trud` reads it.
    ///
    /// `base_url` is the address of your test server, as given to
    /// `nhs_trud::Client::with_base_url`. For a client whose key is `KEY`, answer
    /// `/keys/KEY/items/24/releases` with this list, and
    /// `/keys/KEY/items/24/releases?latest` with a list of one. Each archive's
    /// address starts `/keys/deadc0de/content/items/24/`: answer those with
    /// [`Fake::TRUD_ARCHIVE`], and the download passes the client's checks.
    ///
    /// The newest release is always dated 1 January 2026, as the files of
    /// [`Fake::write_dmd`] are. The seed decides only the time of day at which
    /// each archive was last changed. There are no PGP signatures.
    ///
    /// Returns [`io::ErrorKind::InvalidInput`], and writes nothing, if there are
    /// more than [`Fake::MAX_TRUD_RELEASES`], or if `base_url` has a character
    /// that no URL has.
    ///
    /// ```
    /// use nhs_fake::Fake;
    ///
    /// let mut json = Vec::new();
    /// Fake::new(42).write_trud_releases("http://127.0.0.1:8080", 3, &mut json)?;
    /// let json = String::from_utf8(json)?;
    /// let releases = nhs_trud::parse_releases(&json, None)?.releases;
    /// assert_eq!(releases.len(), 3);
    /// assert!(releases[0].release_date > releases[1].release_date);
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    pub fn write_trud_releases<W: Write>(
        &self,
        base_url: &str,
        count: usize,
        mut writer: W,
    ) -> io::Result<()> {
        let invalid = |message| Err(io::Error::new(io::ErrorKind::InvalidInput, message));
        if count > Self::MAX_TRUD_RELEASES {
            let most = Self::MAX_TRUD_RELEASES;
            return invalid(format!("there are at most {most} fake TRUD releases"));
        }
        // These would also need escaping in JSON.
        if base_url.contains(|c: char| c.is_control() || matches!(c, '"' | '\\' | ' ')) {
            return invalid("the base URL is not a URL".to_owned());
        }
        let base_url = base_url.trim_end_matches('/');
        let size = Self::TRUD_ARCHIVE.len();
        let newest = Date::constant(2026, 1, 1);

        let w = &mut writer;
        write!(w, "{{\n  \"apiVersion\" : \"1\",\n  \"releases\" : [ ")?;
        for index in 0..count {
            let date = newest - WEEK * index as u32;
            // Counted from the oldest, so that a longer list only adds to the end.
            let week = Self::MAX_TRUD_RELEASES - 1 - index;
            let version = format!("{}.{}.0", week / 52 + 1, week % 52);
            let file = format!("nhsbsa_dmd_{version}_{}000001.zip", date.strftime("%Y%m%d"));
            let second = Rng::new(self.seed, 40, index as u64).below(24 * 60 * 60);
            let (hour, minute, second) = (second / 3600, second / 60 % 60, second % 60);
            let comma = if index == 0 { "" } else { ", " };
            write!(
                w,
                r#"{comma}{{
    "id" : "{file}",
    "name" : "Release {version}",
    "releaseDate" : "{date}",
    "archiveFileUrl" : "{base_url}/keys/deadc0de/content/items/24/{file}",
    "archiveFileName" : "{file}",
    "archiveFileSizeBytes" : {size},
    "archiveFileSha256" : "{ARCHIVE_SHA256}",
    "archiveFileLastModifiedTimestamp" : "{date}T{hour:02}:{minute:02}:{second:02}.000Z"
  }}"#
            )?;
        }
        write!(
            w,
            " ],\n  \"httpStatus\" : 200,\n  \"message\" : \"OK\"\n}}\n"
        )?;
        writer.flush()
    }
}
