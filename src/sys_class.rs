use std::borrow::Cow;
use std::fmt::Display;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::str::FromStr;

use crate::error::{Error, Result};

/// Returns the root path for sysfs lookups.
///
/// If the `SYSFS_CLASS_ROOT` environment variable is set and non-empty, it is used
/// as the sysfs root. Otherwise `/sys` is used.
///
/// This enables testing by pointing at a mock filesystem tree.
fn sysfs_root() -> PathBuf {
    match std::env::var("SYSFS_CLASS_ROOT") {
        Ok(v) if !v.is_empty() => PathBuf::from(v),
        _ => PathBuf::from("/sys"),
    }
}

/// The core trait for typed sysfs class entries.
///
/// Types implementing this trait represent entries under a specific sysfs
/// class directory (e.g. `/sys/class/backlight/`, `/sys/class/net/`).
///
/// # Required methods
///
/// - [`class()`](Self::class): the subdirectory name under `/sys/{base}/`
/// - [`from_path_inner(path)`](Self::from_path_inner): construct from a path without validation
/// - [`path()`](Self::path): return the stored path
///
/// # Provided methods
///
/// Discovery methods ([`all()`](Self::all), [`iter()`](Self::iter), [`new()`](Self::new))
/// and file I/O helpers ([`read_file()`](Self::read_file), [`write_file()`](Self::write_file),
/// [`parse_file()`](Self::parse_file), [`trim_file()`](Self::trim_file)).
pub trait SysClass: Sized {
    /// The base directory under the sysfs root.
    ///
    /// Defaults to `"class"`. Override for entries under `/sys/bus/` (e.g. PCI).
    fn base() -> &'static str {
        "class"
    }

    /// The class subdirectory name (e.g. `"backlight"`, `"net"`, `"hwmon"`).
    fn class() -> &'static str;

    /// Construct an instance from an absolute path **without** validating that
    /// the path points to a valid sysfs entry.
    ///
    /// This is used internally by [`from_path`](Self::from_path) after validation.
    /// Callers must ensure the path corresponds to a valid entry of this class.
    fn from_path_inner(path: PathBuf) -> Self;

    /// Return the filesystem path of this sysfs entry.
    fn path(&self) -> &Path;

    /// Return the full directory path for this class under sysfs.
    ///
    /// Respects `SYSFS_CLASS_ROOT` for testability.
    fn dir() -> PathBuf {
        sysfs_root().join(Self::base()).join(Self::class())
    }

    /// Create an instance from a path, validating that it is a child of [`dir()`](Self::dir).
    ///
    /// # Errors
    ///
    /// Returns [`Error::InvalidEntry`] if the path's parent does not match the
    /// expected class directory. Returns [`Error::Io`] if the path cannot be
    /// accessed.
    fn from_path(path: &Path) -> Result<Self> {
        let parent = path.parent().ok_or_else(|| Error::InvalidEntry {
            path: path.to_owned(),
            reason: format!("path has no parent: {}", path.display()),
        })?;

        let dir = Self::dir();
        if parent != dir {
            return Err(Error::InvalidEntry {
                path: path.to_owned(),
                reason: format!(
                    "parent '{}' does not match expected class directory '{}'",
                    parent.display(),
                    dir.display()
                ),
            });
        }

        // Verify the path is an accessible directory
        if !path.is_dir() {
            return Err(io::Error::new(
                io::ErrorKind::NotFound,
                format!("not a directory: {}", path.display()),
            )
            .into());
        }

        Ok(Self::from_path_inner(path.to_owned()))
    }

    /// Enumerate all entries in this class.
    ///
    /// # Errors
    ///
    /// Returns [`Error::Io`] if the class directory cannot be read.
    fn all() -> Result<Vec<Self>> {
        let mut entries = Vec::new();

        for entry_res in fs::read_dir(Self::dir())? {
            let entry = entry_res?;
            entries.push(Self::from_path(&entry.path())?);
        }

        Ok(entries)
    }

    /// Return a lazy iterator over all entries in this class.
    fn iter() -> Box<dyn Iterator<Item = Result<Self>>>
    where
        Self: 'static,
    {
        match fs::read_dir(Self::dir()) {
            Ok(entries) => Box::new(entries.map(|entry_res| {
                entry_res
                    .map_err(Error::from)
                    .and_then(|entry| Self::from_path(&entry.path()))
            })),
            Err(why) => Box::new(std::iter::once(Err(Error::from(why)))),
        }
    }

    /// Create an instance by its identifier (the directory name under the class).
    ///
    /// # Errors
    ///
    /// Returns an error if no entry with the given `id` exists.
    fn new(id: &str) -> Result<Self> {
        Self::from_path(&Self::dir().join(id))
    }

    /// Return the identifier (directory name) of this entry.
    ///
    /// Returns a `Cow<'_, str>` to handle the rare case of non-UTF-8 filenames
    /// without panicking.
    fn id(&self) -> Cow<'_, str> {
        self.path()
            .file_name()
            .map(|name| name.to_string_lossy())
            .unwrap_or(Cow::Borrowed("<unknown>"))
    }

    /// Read the contents of a file relative to this entry's path.
    ///
    /// # Errors
    ///
    /// Returns [`Error::Io`] if the file cannot be opened or read.
    fn read_file<P: AsRef<Path>>(&self, name: P) -> Result<String> {
        let path = self.path().join(name.as_ref());
        let data = fs::read_to_string(&path)?;
        Ok(data)
    }

    /// Read and parse a numeric (or `FromStr`) file under this entry.
    ///
    /// # Errors
    ///
    /// Returns [`Error::Io`] if the file cannot be read.
    /// Returns [`Error::ParseFailed`] if the contents cannot be parsed.
    fn parse_file<F: FromStr, P: AsRef<Path>>(&self, name: P) -> Result<F>
    where
        F::Err: Display,
    {
        let path = self.path().join(name.as_ref());
        let data = fs::read_to_string(&path)?;
        let trimmed = data.trim();
        trimmed.parse().map_err(|err: F::Err| Error::ParseFailed {
            path: path.clone(),
            expected: std::any::type_name::<F>(),
            message: err.to_string(),
        })
    }

    /// Read a file and trim leading/trailing whitespace.
    ///
    /// # Errors
    ///
    /// Returns [`Error::Io`] if the file cannot be read.
    fn trim_file<P: AsRef<Path>>(&self, name: P) -> Result<String> {
        let data = self.read_file(name)?;
        Ok(data.trim().to_string())
    }

    /// Write data to a file under this entry.
    ///
    /// # Errors
    ///
    /// Returns [`Error::Io`] if the file cannot be opened or written.
    fn write_file<P: AsRef<Path>, S: AsRef<[u8]>>(&self, name: P, data: S) -> Result<()> {
        let path = self.path().join(name.as_ref());
        fs::write(&path, data.as_ref())?;
        Ok(())
    }
}
