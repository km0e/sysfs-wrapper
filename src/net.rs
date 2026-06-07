use std::path::{Path, PathBuf};

use crate::{Result, SysClass};

/// A network interface in `/sys/class/net/`.
///
/// Provides access to network interface attributes such as address, speed,
/// duplex, MTU, and operational state. Use [`statistics()`](Self::statistics)
/// to access RX/TX counters.
#[derive(Debug, Clone)]
pub struct Net {
    path: PathBuf,
}

impl SysClass for Net {
    fn class() -> &'static str {
        "net"
    }

    fn from_path_inner(path: PathBuf) -> Self {
        Self { path }
    }

    fn path(&self) -> &Path {
        &self.path
    }
}

impl Net {
    /// Returns a [`NetStatistics`] handle that provides RX/TX counters for
    /// this interface.
    pub fn statistics(&self) -> NetStatistics<'_> {
        NetStatistics { parent: self }
    }

    attr!(addr_assign_type -> u8);
    attr!(addr_len -> u16);
    attr!(address -> String);
    attr!(broadcast -> String);
    attr!(carrier -> u16);
    attr!(carrier_changes -> u16);
    attr!(carrier_down_count -> u16);
    attr!(carrier_up_count -> u16);
    attr!(dev_id -> String);
    attr!(dev_port -> u16);
    attr!(dormant -> u8);
    attr!(duplex -> String);
    attr!(mtu -> u32);
    attr!(operstate -> String);
    attr!(speed -> u32);
    attr!(tx_queue_len -> u32);
}

/// Network interface statistics (RX/TX counters).
///
/// Obtained via [`Net::statistics()`].
#[derive(Debug)]
pub struct NetStatistics<'a> {
    parent: &'a Net,
}

impl<'a> NetStatistics<'a> {
    const DIR: &'static str = "statistics";

    /// Received bytes.
    pub fn rx_bytes(&self) -> Result<u64> {
        self.parent.parse_file(format!("{}/rx_bytes", Self::DIR))
    }

    /// Received packets.
    pub fn rx_packets(&self) -> Result<u64> {
        self.parent.parse_file(format!("{}/rx_packets", Self::DIR))
    }

    /// Transmitted bytes.
    pub fn tx_bytes(&self) -> Result<u64> {
        self.parent.parse_file(format!("{}/tx_bytes", Self::DIR))
    }

    /// Transmitted packets.
    pub fn tx_packets(&self) -> Result<u64> {
        self.parent.parse_file(format!("{}/tx_packets", Self::DIR))
    }
}
