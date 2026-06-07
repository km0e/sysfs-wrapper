use super::Temp;
use crate::hwmon::sub::HwMonSub;
use crate::{Result, SysClass};

/// Type alias for a temperature sensor sub-device.
pub type HwMonTemp<'a> = HwMonSub<'a, Temp>;

impl<'a> HwMonSub<'a, Temp> {
    /// Critical low temperature.
    pub fn lcrit(&self) -> Result<i32> {
        self.hwmon.parse_file(format!("temp{}_lcrit", self.id))
    }

    /// Critical temperature.
    pub fn crit(&self) -> Result<i32> {
        self.hwmon.parse_file(format!("temp{}_crit", self.id))
    }

    /// Emergency temperature threshold.
    pub fn emergency(&self) -> Result<i32> {
        self.hwmon.parse_file(format!("temp{}_emergency", self.id))
    }
}
