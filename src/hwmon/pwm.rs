use super::Pwm;
use crate::hwmon::sub::HwMonSub;
use crate::{Result, SysClass};

/// Type alias for a PWM output sub-device.
pub type HwMonPwm<'a> = HwMonSub<'a, Pwm>;

impl<'a> HwMonSub<'a, Pwm> {
    /// PWM frequency.
    pub fn freq(&self) -> Result<u32> {
        self.hwmon.parse_file(format!("pwm{}_freq", self.id))
    }

    /// PWM enable mode.
    pub fn enable(&self) -> Result<u8> {
        self.hwmon.parse_file(format!("pwm{}_enable", self.id))
    }

    /// PWM mode.
    pub fn mode(&self) -> Result<u8> {
        self.hwmon.parse_file(format!("pwm{}_mode", self.id))
    }
}
