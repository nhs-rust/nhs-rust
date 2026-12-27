/// Errors from reading dm+d files.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum Error {
    /// An I/O error.
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    /// An XML or deserialization error.
    #[error("XML error: {0}")]
    Xml(#[source] Box<dyn std::error::Error + Send + Sync>),
    /// A required file was not found in a release directory.
    #[error("missing dm+d file: {0:?}")]
    MissingFile(crate::FileKind),
    /// More than one file matched in a release directory.
    #[error("ambiguous dm+d file: {0:?} matches {1:?}")]
    AmbiguousFile(crate::FileKind, Vec<std::path::PathBuf>),
}

// Not a `From` impl, which would make `quick-xml` part of the public API.
pub(crate) fn xml(error: impl Into<quick_xml::DeError>) -> Error {
    match error.into() {
        quick_xml::DeError::InvalidXml(quick_xml::Error::Io(e)) => {
            Error::Io(std::io::Error::new(e.kind(), e))
        }
        e => Error::Xml(Box::new(e)),
    }
}
