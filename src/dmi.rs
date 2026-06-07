use std::path::{Path, PathBuf};

use crate::{Error, Result};

/// Helper: return the sysfs root, respecting `SYSFS_CLASS_ROOT`.
fn sysfs_root() -> PathBuf {
    match std::env::var("SYSFS_CLASS_ROOT") {
        Ok(v) if !v.is_empty() => PathBuf::from(v),
        _ => PathBuf::from("/sys"),
    }
}

/// DMI/SMBIOS identifiers from `/sys/class/dmi/id/`.
///
/// Unlike other types in this crate, `DmiId` is a singleton — the DMI ID
/// directory contains a fixed set of files, not per-device subdirectories.
/// Use [`DmiId::new()`] to open the interface.
///
/// # Example
///
/// ```rust,no_run
/// use sysfs_wrapper::DmiId;
///
/// let dmi = DmiId::new()?;
/// println!("BIOS version: {}", dmi.bios_version()?);
/// println!("Product:      {}", dmi.product_name()?);
/// # Ok::<(), sysfs_wrapper::Error>(())
/// ```
#[derive(Debug, Clone)]
pub struct DmiId {
    path: PathBuf,
}

impl DmiId {
    /// Open the DMI ID interface.
    ///
    /// Returns an error if the DMI ID directory does not exist (e.g. the
    /// `CONFIG_DMI_SYSFS` kernel option is disabled).
    pub fn new() -> Result<Self> {
        let path = sysfs_root().join("class/dmi/id");
        if !path.is_dir() {
            return Err(Error::InvalidEntry {
                path,
                reason: "DMI ID directory not found. Is CONFIG_DMI_SYSFS enabled?".into(),
            });
        }
        Ok(Self { path })
    }

    /// Return the path to the DMI ID directory.
    pub fn path(&self) -> &Path {
        &self.path
    }

    // BIOS identifiers
    attr!(bios_date -> String);
    attr!(bios_vendor -> String);
    attr!(bios_version -> String);

    // Board identifiers
    attr!(board_asset_tag -> String);
    attr!(board_name -> String);
    attr!(board_serial -> String);
    attr!(board_vendor -> String);
    attr!(board_version -> String);

    // Chassis identifiers
    attr!(chassis_asset_tag -> String);
    attr!(chassis_name -> String);
    attr!(chassis_serial -> String);
    attr!(chassis_vendor -> String);
    attr!(chassis_version -> String);

    // Misc
    attr!(modalias -> String);

    // Product identifiers
    attr!(product_family -> String);
    attr!(product_name -> String);
    attr!(product_serial -> String);
    attr!(product_sku -> String);
    attr!(product_uuid -> String);
    attr!(product_version -> String);

    // System vendor
    attr!(sys_vendor -> String);
}

// ── Internal: delegate attr! to SysClass-like file access ──────────

impl DmiId {
    fn read_file<P: AsRef<Path>>(&self, name: P) -> Result<String> {
        std::fs::read_to_string(self.path.join(name.as_ref())).map_err(Error::from)
    }

    fn trim_file<P: AsRef<Path>>(&self, name: P) -> Result<String> {
        let data = self.read_file(name)?;
        Ok(data.trim().to_string())
    }
}
