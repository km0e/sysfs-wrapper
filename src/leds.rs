use std::path::{Path, PathBuf};

use crate::{Brightness, Result, SysClass};

/// Fetch and modify brightness of LED controllers.
///
/// Represents an LED device under `/sys/class/leds/<name>/`.
#[derive(Debug, Clone)]
pub struct Leds {
    path: PathBuf,
}

impl SysClass for Leds {
    fn class() -> &'static str {
        "leds"
    }

    fn from_path_inner(path: PathBuf) -> Self {
        Self { path }
    }

    fn path(&self) -> &Path {
        &self.path
    }
}

impl Leds {
    /// Returns an iterator over LED devices whose ID contains `"kbd_backlight"`.
    ///
    /// Useful for finding keyboard backlight controls among all LEDs.
    pub fn iter_keyboards() -> impl Iterator<Item = Result<Self>> {
        Self::iter().filter(|result| {
            result
                .as_ref()
                .ok()
                .is_none_or(|led| led.id().contains("kbd_backlight"))
        })
    }
}

impl Brightness for Leds {}
