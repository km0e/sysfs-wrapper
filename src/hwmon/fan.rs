use super::Fan;
use crate::hwmon::sub::HwMonSub;
use crate::{Result, SysClass};

/// Type alias for a fan sensor sub-device.
pub type HwMonFan<'a> = HwMonSub<'a, Fan>;

impl<'a> HwMonSub<'a, Fan> {
    /// Target speed.
    pub fn target(&self) -> Result<u32> {
        self.hwmon.parse_file(format!("fan{}_target", self.id))
    }

    /// Fan divisor.
    pub fn div(&self) -> Result<u8> {
        self.hwmon.parse_file(format!("fan{}_div", self.id))
    }

    /// Pulses per revolution.
    pub fn pulses(&self) -> Result<u8> {
        self.hwmon.parse_file(format!("fan{}_pulses", self.id))
    }
}
