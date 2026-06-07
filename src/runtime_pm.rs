use crate::Result;

/// Control whether a device uses runtime power management.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum RuntimePowerManagement {
    /// Enable runtime power management (maps to `"auto"` in sysfs).
    On,
    /// Disable runtime power management (maps to `"on"` in sysfs).
    Off,
}

impl From<RuntimePowerManagement> for &'static str {
    fn from(pm: RuntimePowerManagement) -> &'static str {
        match pm {
            RuntimePowerManagement::On => "auto",
            RuntimePowerManagement::Off => "on",
        }
    }
}

/// Trait for devices that support runtime power management control.
pub trait RuntimePM {
    /// Set the runtime power management state.
    fn set_runtime_pm(&self, state: RuntimePowerManagement) -> Result<()>;
}
