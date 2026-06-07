//! # sysfs-wrapper
//!
//! Typed Rust wrappers for Linux sysfs entries under `/sys/class/` and `/sys/bus/`.
//!
//! Each struct in this crate wraps a specific sysfs device directory and exposes
//! kernel attributes as typed methods. Discovery methods ([`SysClass::all()`],
//! [`SysClass::iter()`], [`SysClass::new()`]) enumerate devices in a class.
//!
//! ## Supported classes
//!
//! | Struct | Sysfs path | Description |
//! |--------|------------|-------------|
//! | [`Backlight`] | `/sys/class/backlight/<name>/` | Backlight brightness control |
//! | [`Block`] | `/sys/class/block/<name>/` | Block device attributes |
//! | [`DmiId`] | `/sys/class/dmi/id/` | DMI/SMBIOS identifiers |
//! | [`HwMon`] | `/sys/class/hwmon/<name>/` | Hardware monitoring |
//! | [`Leds`] | `/sys/class/leds/<name>/` | LED brightness control |
//! | [`Net`] | `/sys/class/net/<name>/` | Network interface attributes |
//! | [`PciDevice`] | `/sys/bus/pci/devices/<addr>/` | PCI device attributes |
//! | [`PciDriver`] | `/sys/bus/pci/drivers/<name>/` | PCI driver bind/unbind |
//! | [`ScsiHost`] | `/sys/class/scsi_host/<name>/` | SCSI host parameters |
//!
//! ## Basic usage
//!
//! ```rust,no_run
//! use sysfs_wrapper::{SysClass, Backlight, Brightness};
//!
//! for dev in Backlight::all()? {
//!     println!("{}: {}/{}",
//!         dev.id(),
//!         dev.brightness()?,
//!         dev.max_brightness()?,
//!     );
//! }
//! # Ok::<(), sysfs_wrapper::Error>(())
//! ```
//!
//! ## Testing
//!
//! Set the `SYSFS_CLASS_ROOT` environment variable to redirect sysfs lookups to a
//! mock filesystem tree:
//!
//! ```bash
//! SYSFS_CLASS_ROOT=/tmp/mock-sysfs cargo test
//! ```

// Core modules
pub use crate::error::{Error, Result};
mod error;

pub use crate::sys_class::SysClass;
mod sys_class;

#[macro_use]
mod macros;

// Device modules
pub use crate::backlight::Backlight;
mod backlight;

pub use crate::brightness::Brightness;
mod brightness;

pub use crate::block::{Block, BlockScheduler, SlaveIter};
mod block;

pub use crate::dmi::DmiId;
mod dmi;

pub use crate::hwmon::{HwMon, HwMonFan, HwMonPwm, HwMonTemp};
mod hwmon;

pub use crate::leds::Leds;
mod leds;

pub use crate::net::{Net, NetStatistics};
mod net;

pub use crate::pci_bus::{PciDevice, PciDriver};
mod pci_bus;

pub use crate::runtime_pm::{RuntimePM, RuntimePowerManagement};
mod runtime_pm;

pub use crate::scsi_host::ScsiHost;
mod scsi_host;

// Re-export itoa for use in macros
#[doc(hidden)]
pub use itoa;
