use crate::{Result, SysClass};

/// Trait for backlight and LED devices that support brightness control.
pub trait Brightness: SysClass {
    trait_attr!(brightness);
    //  ^ default: parse_file as u64

    trait_attr!(max_brightness);

    /// Set the brightness value.
    fn set_brightness(&self, input: u64) -> Result<()> {
        let mut buf = crate::itoa::Buffer::new();
        self.write_file("brightness", buf.format(input))
    }

    /// Set brightness as a percentage of `max_brightness`, but only if the
    /// resulting value is lower than the current brightness.
    ///
    /// Returns `Ok(())` if the brightness was set or was already low enough.
    fn set_if_lower_than(&self, percent: u64) -> Result<()> {
        let max = self.max_brightness()?;
        let current = self.brightness()?;

        let new = max * percent / 100;
        if new < current {
            self.set_brightness(new)
        } else {
            Ok(())
        }
    }
}
