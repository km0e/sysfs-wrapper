use std::path::{Path, PathBuf};

use crate::{Brightness, SysClass};

/// Fetch and modify brightness values of backlight controls.
///
/// Represents a backlight device under `/sys/class/backlight/<name>/`.
///
/// # Example
///
/// ```rust,no_run
/// use sysfs_wrapper::{SysClass, Backlight, Brightness};
///
/// for dev in Backlight::all()? {
///     println!("{}: brightness = {}", dev.id(), dev.brightness()?);
/// }
/// # Ok::<(), sysfs_wrapper::Error>(())
/// ```
#[derive(Debug, Clone)]
pub struct Backlight {
    path: PathBuf,
}

impl SysClass for Backlight {
    fn class() -> &'static str {
        "backlight"
    }

    fn from_path_inner(path: PathBuf) -> Self {
        Self { path }
    }

    fn path(&self) -> &Path {
        &self.path
    }
}

impl Backlight {
    // actual_brightness: actual brightness value (may differ from requested during transitions)
    attr!(actual_brightness);

    // bl_power: backlight power state (0 = off, non-zero = on)
    attr!(bl_power);

    // type_: backlight type (e.g. "firmware", "platform", "raw")
    attr!(path = "type", type_ -> String);
}

impl Brightness for Backlight {}
