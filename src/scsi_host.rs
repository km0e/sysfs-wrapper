use std::path::{Path, PathBuf};

use crate::{Result, SysClass};

/// Fetch and modify SCSI host parameters.
///
/// Represents a SCSI host under `/sys/class/scsi_host/<name>/`.
#[derive(Debug, Clone)]
pub struct ScsiHost {
    path: PathBuf,
}

impl SysClass for ScsiHost {
    fn class() -> &'static str {
        "scsi_host"
    }

    fn from_path_inner(path: PathBuf) -> Self {
        Self { path }
    }

    fn path(&self) -> &Path {
        &self.path
    }
}

impl ScsiHost {
    attr!(active_mod -> String);

    attr!(can_queue -> i32);

    attr!(host_busy -> u8);

    attr!(link_power_management_policy -> String);

    /// Set the link power management policy.
    ///
    /// Tries each profile in order and returns the first one that succeeds.
    /// Returns the name of the successfully-applied profile.
    ///
    /// # Panics
    ///
    /// Panics in debug builds if `profiles` is empty.
    pub fn set_link_power_management_policy<'b>(&self, profiles: &[&'b str]) -> Result<&'b str> {
        debug_assert!(
            !profiles.is_empty(),
            "at least one profile must be specified"
        );

        let mut last_result = Ok(());
        let mut last_prof = "";

        for prof in profiles {
            last_result = self.write_file("link_power_management_policy", prof);
            last_prof = prof;
            if last_result.is_ok() {
                break;
            }
        }

        last_result.map(|_| last_prof)
    }

    attr!(proc_name -> String);

    attr!(sg_tablesize -> i32);

    attr!(state -> String);

    attr!(supported_mode -> u8);

    attr!(use_blk_mq -> u8);
}
