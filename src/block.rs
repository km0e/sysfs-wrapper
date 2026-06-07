use std::path::{Path, PathBuf};

use crate::{Result, SysClass};

/// A block device in `/sys/class/block/`.
///
/// Provides access to block device attributes including I/O scheduler settings,
/// queue parameters, and device information.
#[derive(Clone, Debug, Eq, Hash, PartialEq, PartialOrd, Ord)]
pub struct Block {
    path: PathBuf,
}

impl SysClass for Block {
    fn class() -> &'static str {
        "block"
    }

    fn from_path_inner(path: PathBuf) -> Self {
        Self { path }
    }

    fn path(&self) -> &Path {
        &self.path
    }
}

impl Block {
    // ── Convenience ──────────────────────────────────────────

    /// Returns `true` if a `device` subdirectory exists under this block device.
    pub fn has_device(&self) -> bool {
        self.path.join("device").exists()
    }

    /// Returns child block devices (e.g. partitions) whose parent is this device.
    pub fn children(&self) -> Result<Vec<Self>> {
        let mut children: Vec<Self> = Block::all()?
            .into_iter()
            .filter(|child| {
                child
                    .parent_device()
                    .is_some_and(|parent| parent.path() == self.path)
            })
            .collect();
        children.sort_unstable();
        Ok(children)
    }

    /// Returns the parent block device for a partition.
    ///
    /// Computes the parent by stripping the partition number suffix from the
    /// device path. Returns `None` if this is not a partition.
    pub fn parent_device(&self) -> Option<Block> {
        self.partition().ok().and_then(|partition| {
            let path = self.path().to_str()?;
            let suffix_len = partition.to_string().len();
            let pos = path.len().saturating_sub(suffix_len + 1);
            let parent_path = Path::new(&path[..pos]);
            // Only return if the parent path is different (non-empty prefix)
            if !parent_path.as_os_str().is_empty() {
                Some(Block::from_path_inner(parent_path.to_path_buf()))
            } else {
                None
            }
        })
    }

    /// Returns an iterator over slave devices (for stacked block devices).
    ///
    /// Returns `None` if this device has no `slaves` directory.
    pub fn slaves(&self) -> Option<Result<SlaveIter>> {
        let slaves_path = self.path.join("slaves");
        if slaves_path.exists() {
            Some(match std::fs::read_dir(&slaves_path) {
                Ok(entries) => Ok(Box::new(entries.map(|entry| Ok(entry?.path())))),
                Err(why) => Err(crate::Error::from(why)),
            })
        } else {
            None
        }
    }

    // ── Base properties ──────────────────────────────────────

    attr!(alignment_offset);
    attr!(capability -> u8);
    attr!(dev -> String);
    attr!(discard_alignment);
    attr!(events);
    attr!(events_async);
    attr!(events_poll_msecs);
    attr!(ext_range);
    attr!(hidden -> u8);
    attr!(inflight -> String);
    attr!(partition -> u8);
    attr!(range);
    attr!(removable -> u8);
    attr!(ro -> u8);
    attr!(size);
    attr!(start);
    attr!(stat -> u8);
    attr!(subsystem -> u8);
    attr!(uevent -> String);

    // ── Device ───────────────────────────────────────────────

    attr!(path = "device/device_blocked", device_blocked -> u8);
    attr!(path = "device/device_busy", device_busy -> u8);
    attr!(path = "device/model", device_model -> String);
    attr!(path = "device/rev", device_rev -> String);
    attr!(path = "device/state", device_state -> String);
    attr!(path = "device/vendor", device_vendor -> String);

    // ── Queue ────────────────────────────────────────────────

    attr!(path = "queue/add_random", queue_add_random);
    attr!(path = "queue/chunk_sectors", queue_chunk_sectors);
    attr!(path = "queue/dax", queue_dax);
    attr!(
        path = "queue/discard_granularity",
        queue_discard_granularity
    );
    attr!(path = "queue/discard_max_bytes", queue_discard_max_bytes);
    attr!(
        path = "queue/discard_max_hw_bytes",
        queue_discard_max_hw_bytes
    );
    attr!(
        path = "queue/discard_zeroes_data",
        queue_discard_zeroes_data
    );
    attr!(path = "queue/fua", queue_fua);
    attr!(path = "queue/hw_sector_size", queue_hw_sector_size);
    attr!(path = "queue/io_poll", queue_io_poll);
    attr!(path = "queue/io_poll_delay", queue_io_poll_delay);
    attr!(path = "queue/iostats", queue_iostats);
    attr!(path = "queue/logical_block_size", queue_logical_block_size);
    attr!(
        path = "queue/max_discard_segments",
        queue_max_discard_segments
    );
    attr!(path = "queue/max_hw_sectors_kb", queue_max_hw_sectors_kb);
    attr!(
        path = "queue/max_integrity_segments",
        queue_max_integrity_segments
    );
    attr!(path = "queue/max_sectors_kb", queue_max_sectors_kb);
    attr!(path = "queue/max_segment_size", queue_max_segment_size);
    attr!(path = "queue/max_segments", queue_max_segments);
    attr!(path = "queue/minimum_io_size", queue_minimum_io_size);
    attr!(path = "queue/nomerges", queue_nomerges);
    attr!(path = "queue/nr_requests", queue_nr_requests);
    attr!(path = "queue/optimal_io_size", queue_optimal_io_size);
    attr!(
        path = "queue/physical_block_size",
        queue_physical_block_size
    );
    attr!(path = "queue/read_ahead_kb", queue_read_ahead_kb);
    attr!(path = "queue/rotational", queue_rotational -> u8);
    attr!(path = "queue/rq_affinity", queue_rq_affinity);

    /// Returns the I/O scheduler state: the currently active scheduler and
    /// the list of available schedulers.
    ///
    /// Parses the `queue/scheduler` file which contains a list of scheduler
    /// names with the active one in brackets, e.g. `[mq-deadline] none`.
    pub fn queue_scheduler(&self) -> Result<BlockScheduler> {
        let data = self.read_file("queue/scheduler")?;
        let mut active: usize = 0;
        let mut schedules = Vec::new();

        for token in data.split_whitespace() {
            let name =
                if let Some(inner) = token.strip_prefix('[').and_then(|t| t.strip_suffix(']')) {
                    active = schedules.len();
                    inner
                } else {
                    token
                };
            schedules.push(name.to_owned());
        }

        Ok(BlockScheduler {
            active: active as u8,
            schedules,
        })
    }

    attr!(path = "queue/write_cache", queue_write_cache -> String);
    attr!(
        path = "queue/write_same_max_bytes",
        queue_write_same_max_bytes
    );
    attr!(
        path = "queue/write_zeroes_max_bytes",
        queue_write_zeroes_max_bytes
    );
    attr!(path = "queue/zoned", queue_zoned -> String);

    // ── Queue / IOSched ──────────────────────────────────────

    attr!(
        path = "queue/iosched/back_seek_max",
        queue_iosched_back_seek_max
    );
    attr!(
        path = "queue/iosched/back_seek_penalty",
        queue_iosched_back_seek_penalty
    );
    attr!(
        path = "queue/iosched/fifo_expire_async",
        queue_iosched_fifo_expire_async
    );
    attr!(
        path = "queue/iosched/fifo_expire_sync",
        queue_iosched_fifo_expire_sync
    );
    attr!(path = "queue/iosched/group_idle", queue_iosched_group_idle);
    attr!(
        path = "queue/iosched/group_idle_us",
        queue_iosched_group_idle_us
    );
    attr!(path = "queue/iosched/low_latency", queue_iosched_low_latency -> u8);
    attr!(path = "queue/iosched/quantum", queue_iosched_quantum);
    attr!(
        path = "queue/iosched/slice_async",
        queue_iosched_slice_async
    );
    attr!(
        path = "queue/iosched/slice_async_rq",
        queue_iosched_slice_async_rq
    );
    attr!(
        path = "queue/iosched/slice_async_us",
        queue_iosched_slice_async_us
    );
    attr!(path = "queue/iosched/slice_idle", queue_iosched_slice_idle -> u8);
    attr!(
        path = "queue/iosched/slice_idle_us",
        queue_iosched_slice_idle_us
    );
    attr!(path = "queue/iosched/slice_sync", queue_iosched_slice_sync);
    attr!(
        path = "queue/iosched/slice_sync_us",
        queue_iosched_slice_sync_us
    );
    attr!(
        path = "queue/iosched/target_latency",
        queue_iosched_target_latency
    );
    attr!(
        path = "queue/iosched/target_latency_us",
        queue_iosched_target_latency_us
    );
}

/// Type alias for slave device iterators.
pub type SlaveIter = Box<dyn Iterator<Item = Result<PathBuf>>>;

/// Parsed state of an I/O scheduler.
///
/// Holds the active scheduler index and the list of available scheduler names.
#[derive(Debug, Clone)]
pub struct BlockScheduler {
    schedules: Vec<String>,
    active: u8,
}

impl BlockScheduler {
    /// Create a new `BlockScheduler` from a list of scheduler names and an
    /// active index.
    ///
    /// # Panics
    ///
    /// Panics if `active` is out of bounds for `schedules`.
    pub fn new(schedules: Vec<String>, active: u8) -> Self {
        assert!(
            (active as usize) < schedules.len(),
            "active index out of bounds"
        );
        Self { schedules, active }
    }

    /// Returns the name of the currently active I/O scheduler.
    pub fn active(&self) -> &str {
        &self.schedules[self.active as usize]
    }

    /// Returns the list of available I/O schedulers.
    pub fn schedulers(&self) -> &[String] {
        &self.schedules
    }
}
