/// Errors from reading dm+d files.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// An I/O error.
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    /// An XML or deserialization error.
    #[error("XML error: {0}")]
    Xml(#[from] quick_xml::DeError),
    /// A required file was not found in a release directory.
    #[error("missing dm+d file: {0:?}")]
    MissingFile(crate::FileKind),
    /// More than one file matched in a release directory.
    #[error("ambiguous dm+d file: {0:?} matches {1:?}")]
    AmbiguousFile(crate::FileKind, Vec<std::path::PathBuf>),
}
