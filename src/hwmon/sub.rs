use std::fmt::Display;
use std::marker::PhantomData;
use std::str::FromStr;

use super::HwMonSubType;
use crate::{HwMon, Result, SysClass};

/// A sub-device of a hardware monitoring entry.
///
/// Parameterized by a marker type `T` that determines the attribute prefix
/// and input value type. Use the type aliases [`HwMonFan`], [`HwMonPwm`],
/// and [`HwMonTemp`] instead of naming this type directly.
///
/// [`HwMonFan`]: super::HwMonFan
/// [`HwMonPwm`]: super::HwMonPwm
/// [`HwMonTemp`]: super::HwMonTemp
#[derive(Debug)]
pub struct HwMonSub<'a, T: HwMonSubType> {
    pub(crate) hwmon: &'a HwMon,
    pub(crate) id: u64,
    _marker: PhantomData<T>,
}

/// Build a filename with prefix, id, and suffix (e.g. `fan1_min`).
fn sensor_file(prefix: &str, id: u64, suffix: &str) -> String {
    format!("{}{}_{}", prefix, id, suffix)
}

// Common methods shared by all sub-device types
impl<'a, T> HwMonSub<'a, T>
where
    T: HwMonSubType,
    <T::InputValue as FromStr>::Err: Display,
{
    /// Create a new sub-device handle, validating that it exists by reading
    /// the `input` attribute.
    pub fn new(hwmon: &'a HwMon, id: u64) -> Result<Self> {
        let s = Self {
            hwmon,
            id,
            _marker: PhantomData,
        };
        // Validate existence by reading the input attribute
        s.input()?;
        Ok(s)
    }

    /// Read the current input value.
    pub fn input(&self) -> Result<T::InputValue> {
        self.hwmon
            .parse_file(format!("{}{}", T::PREFIX, self.id) + T::INPUT_SUFFIX)
    }

    /// Read the label (e.g. "CPU Fan", "MB Temp").
    pub fn label(&self) -> Result<String> {
        self.hwmon
            .trim_file(format!("{}{}_label", T::PREFIX, self.id))
    }

    /// Read the minimum value.
    pub fn min(&self) -> Result<T::InputValue> {
        self.hwmon
            .parse_file(sensor_file(T::PREFIX, self.id, "min"))
    }

    /// Read the maximum value.
    pub fn max(&self) -> Result<T::InputValue> {
        self.hwmon
            .parse_file(sensor_file(T::PREFIX, self.id, "max"))
    }
}
