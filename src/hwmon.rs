use std::path::{Path, PathBuf};
use std::str::FromStr;

use crate::{Result, SysClass};

mod sub;

pub use self::fan::HwMonFan;
mod fan;

pub use self::pwm::HwMonPwm;
mod pwm;

pub use self::temp::HwMonTemp;
mod temp;

// ── HwMonSubType trait and marker types ───────────────────────────

/// Marker trait for HwMon sub-device types (fan, PWM, temperature sensor).
pub trait HwMonSubType {
    /// The filename prefix used in sysfs (e.g. `"fan"`, `"pwm"`, `"temp"`).
    const PREFIX: &'static str;
    /// The Rust type returned by the `input` attribute.
    type InputValue: FromStr;
    /// The input filename suffix. Fan/Temp use `"_input"`; Pwm uses `""`.
    const INPUT_SUFFIX: &'static str = "_input";
}

/// Marker type for fan sensors.
pub struct Fan;
impl HwMonSubType for Fan {
    const PREFIX: &'static str = "fan";
    type InputValue = u32;
}

/// Marker type for PWM fan control outputs.
pub struct Pwm;
impl HwMonSubType for Pwm {
    const PREFIX: &'static str = "pwm";
    type InputValue = u8;
    const INPUT_SUFFIX: &'static str = "";
}

/// Marker type for temperature sensors.
pub struct Temp;
impl HwMonSubType for Temp {
    const PREFIX: &'static str = "temp";
    type InputValue = i32;
}

// ── HwMon ────────────────────────────────────────────────────────

/// A hardware monitoring device in `/sys/class/hwmon/`.
///
/// Provides access to fan, PWM, and temperature sensor sub-devices.
///
/// # Example
///
/// ```rust,no_run
/// use sysfs_wrapper::{SysClass, HwMon};
///
/// for hwmon in HwMon::all()? {
///     println!("{}: {}", hwmon.id(), hwmon.name()?);
///     for fan_id in 1..=4 {
///         if let Ok(fan) = hwmon.fan(fan_id) {
///             println!("  fan {}: {} RPM", fan_id, fan.input()?);
///         }
///     }
/// }
/// # Ok::<(), sysfs_wrapper::Error>(())
/// ```
#[derive(Debug, Clone)]
pub struct HwMon {
    path: PathBuf,
}

impl SysClass for HwMon {
    fn class() -> &'static str {
        "hwmon"
    }

    fn from_path_inner(path: PathBuf) -> Self {
        Self { path }
    }

    fn path(&self) -> &Path {
        &self.path
    }
}

impl HwMon {
    /// Read the human-readable name of the hardware monitoring device.
    pub fn name(&self) -> Result<String> {
        self.trim_file("name")
    }

    /// Open a fan sensor sub-device by its numeric ID.
    pub fn fan(&self, id: u64) -> Result<HwMonFan<'_>> {
        HwMonFan::new(self, id)
    }

    /// Open a PWM output sub-device by its numeric ID.
    pub fn pwm(&self, id: u64) -> Result<HwMonPwm<'_>> {
        HwMonPwm::new(self, id)
    }

    /// Open a temperature sensor sub-device by its numeric ID.
    pub fn temp(&self, id: u64) -> Result<HwMonTemp<'_>> {
        HwMonTemp::new(self, id)
    }
}
