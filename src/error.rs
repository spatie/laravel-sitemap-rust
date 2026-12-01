//! Errors reported while preparing, rendering, or writing a sitemap.

use std::path::PathBuf;

/// The result of a sitemap operation.
pub type Result<T> = std::result::Result<T, Error>;

/// A sitemap could not be prepared, rendered, crawled, or written.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum Error {
    /// The input cannot be represented in a sitemap.
    #[error(transparent)]
    Invalid(#[from] InvalidInput),
    /// Reading or writing a local file failed.
    #[error(transparent)]
    Io(#[from] std::io::Error),
    /// Configuring or starting the crawler failed.
    #[error(transparent)]
    Crawl(#[from] spatie_crawler::Error),
    /// The crawler stopped early. Its terminal event provides a diagnostic string.
    #[error("crawl failed: {0}")]
    Generation(String),
    /// Parsing a URL failed.
    #[error(transparent)]
    Url(#[from] url::ParseError),
}

/// Invalid sitemap input that callers can identify without parsing messages.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum InvalidInput {
    /// A base URL contains an unsupported scheme, credentials, query, or fragment.
    #[error("base URL must be HTTP(S), without credentials, query or fragment")]
    BaseUrl,
    /// An output path has no filename.
    #[error("output needs a filename")]
    MissingFilename,
    /// A disk path cannot be represented as UTF-8.
    #[error("disk path must be UTF-8")]
    NonUtf8DiskPath,
    /// Two generated documents would overwrite the same output file.
    #[error("output paths collide: {}", .0.display())]
    OutputCollision(PathBuf),
    /// Text contains a character forbidden in XML 1.0.
    #[error("text contains a character forbidden in XML 1.0: {0:?}")]
    XmlCharacter(char),
    /// An extension option is not a valid XML element name.
    #[error("invalid XML option name: {0}")]
    XmlOptionName(String),
    /// A priority is NaN or infinite when rendered.
    #[error("priority must be finite")]
    NonFinitePriority,
}
