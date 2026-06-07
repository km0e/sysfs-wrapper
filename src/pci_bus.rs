use std::io;
use std::path::{Path, PathBuf};

use crate::{Result, RuntimePM, RuntimePowerManagement, SysClass};

/// A PCI driver in `/sys/bus/pci/drivers/`.
///
/// Provides methods to bind and unbind PCI devices from this driver.
///
/// # Safety note
///
/// `bind()` and `unbind()` write to kernel sysfs files and may cause
/// hardware reconfiguration or data loss. Use with caution.
#[derive(Debug, Clone)]
pub struct PciDriver {
    path: PathBuf,
}

impl SysClass for PciDriver {
    fn base() -> &'static str {
        "bus"
    }

    fn class() -> &'static str {
        "pci/drivers"
    }

    fn from_path_inner(path: PathBuf) -> Self {
        Self { path }
    }

    fn path(&self) -> &Path {
        &self.path
    }
}

impl PciDriver {
    /// Bind a PCI device to this driver.
    pub fn bind(&self, device: &PciDevice) -> io::Result<()> {
        self.write_file("bind", device.id().as_bytes())
            .map_err(|e| io::Error::other(e.to_string()))
    }

    /// Unbind a PCI device from this driver.
    pub fn unbind(&self, device: &PciDevice) -> io::Result<()> {
        self.write_file("unbind", device.id().as_bytes())
            .map_err(|e| io::Error::other(e.to_string()))
    }
}

/// A PCI device in `/sys/bus/pci/devices/`.
///
/// Provides access to PCI configuration space identifiers (vendor, device,
/// class, revision, subsystem IDs) and driver resolution.
#[derive(Debug, Clone)]
pub struct PciDevice {
    path: PathBuf,
}

impl SysClass for PciDevice {
    fn base() -> &'static str {
        "bus"
    }

    fn class() -> &'static str {
        "pci/devices"
    }

    fn from_path_inner(path: PathBuf) -> Self {
        Self { path }
    }

    fn path(&self) -> &Path {
        &self.path
    }
}

/// Internal macro: generates PCI config accessors that parse hex values
/// (e.g. `0x1234`) from sysfs files.
macro_rules! pci_devices {
    ($( fn $method:ident -> $ty:ty; )*) => {
        $(
            /// PCI config value (hex).
            pub fn $method(&self) -> Result<$ty> {
                let raw = self.read_file(stringify!($method))?;
                let hex_str = raw.trim().strip_prefix("0x").unwrap_or(&raw);
                <$ty>::from_str_radix(hex_str.trim(), 16).map_err(|err| {
                    crate::Error::ParseFailed {
                        path: self.path().join(stringify!($method)),
                        expected: stringify!($ty),
                        message: err.to_string(),
                    }
                })
            }
        )*
    };
}

impl PciDevice {
    pci_devices! {
        fn class -> u32;
        fn device -> u16;
        fn revision -> u8;
        fn subsystem_device -> u16;
        fn subsystem_vendor -> u16;
        fn vendor -> u16;
    }

    /// Resolve the driver bound to this PCI device.
    ///
    /// Follows the `driver` symlink in the device's sysfs directory.
    pub fn driver(&self) -> Result<PciDriver> {
        let driver_path = std::fs::canonicalize(self.path.join("driver"))?;
        Ok(PciDriver { path: driver_path })
    }

    /// Remove this PCI device from the system.
    ///
    /// Writes `"1"` to the `remove` sysfs file. This is a kernel-level
    /// operation that may cause data loss or system instability.
    pub fn remove(&self) -> Result<()> {
        self.write_file("remove", "1")
    }
}

impl RuntimePM for PciDevice {
    fn set_runtime_pm(&self, state: RuntimePowerManagement) -> Result<()> {
        self.write_file("power/control", <&'static str>::from(state))
    }
}
