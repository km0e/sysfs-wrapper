use std::fmt;
use std::io;
use std::path::PathBuf;

/// The error type for `sysfs-wrapper` operations.
///
/// Wraps I/O errors and adds context for parse failures and invalid entries.
#[derive(Debug)]
pub enum Error {
    /// An underlying I/O error.
    Io(io::Error),
    /// A sysfs file could not be parsed to the expected type.
    ParseFailed {
        /// The path of the file that failed to parse.
        path: PathBuf,
        /// The name of the expected Rust type.
        expected: &'static str,
        /// The parse error message.
        message: String,
    },
    /// A path is not valid for this sysfs class.
    InvalidEntry {
        /// The path that was rejected.
        path: PathBuf,
        /// The reason the path is invalid.
        reason: String,
    },
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Io(e) => write!(f, "I/O error: {e}"),
            Error::ParseFailed {
                path,
                expected,
                message,
            } => {
                write!(
                    f,
                    "failed to parse {} as {}: {}",
                    path.display(),
                    expected,
                    message
                )
            }
            Error::InvalidEntry { path, reason } => {
                write!(f, "invalid sysfs entry {}: {}", path.display(), reason)
            }
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Error::Io(e) => Some(e),
            Error::ParseFailed { .. } => None,
            Error::InvalidEntry { .. } => None,
        }
    }
}

impl From<io::Error> for Error {
    fn from(e: io::Error) -> Self {
        Error::Io(e)
    }
}

/// Shorthand for `Result<T, Error>`.
pub type Result<T> = std::result::Result<T, Error>;
