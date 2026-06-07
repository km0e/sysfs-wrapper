mod common;
use common::mock_sysfs;

// ── SysClass trait tests ──────────────────────────────────────────────

#[test]
fn sys_class_all_returns_entries() {
    use sysfs_wrapper::{Backlight, SysClass};

    let mock = mock_sysfs(&[
        ("class/backlight/intel_backlight/brightness", "500\n"),
        ("class/backlight/intel_backlight/max_brightness", "1000\n"),
        ("class/backlight/acpi_video0/brightness", "300\n"),
        ("class/backlight/acpi_video0/max_brightness", "1000\n"),
    ]);

    mock.run(|| {
        let devices = Backlight::all().unwrap();
        assert_eq!(devices.len(), 2);
        let ids: Vec<String> = devices.iter().map(|d| d.id().to_string()).collect();
        assert!(ids.contains(&"intel_backlight".into()));
        assert!(ids.contains(&"acpi_video0".into()));
    });
}

#[test]
fn sys_class_new_with_valid_id() {
    use sysfs_wrapper::{Backlight, SysClass};

    let mock = mock_sysfs(&[("class/backlight/intel_backlight/brightness", "500\n")]);

    mock.run(|| {
        let dev = Backlight::new("intel_backlight").unwrap();
        assert_eq!(dev.id(), "intel_backlight");
    });
}

#[test]
fn sys_class_new_with_invalid_id() {
    use sysfs_wrapper::{Backlight, SysClass};

    let mock = mock_sysfs(&[]);
    mock.run(|| {
        let err = Backlight::new("nonexistent").unwrap_err();
        assert!(matches!(
            err,
            sysfs_wrapper::Error::Io(..) | sysfs_wrapper::Error::InvalidEntry { .. }
        ));
    });
}

#[test]
fn sys_class_write_then_read_roundtrips() {
    use sysfs_wrapper::{Backlight, SysClass};

    let mock = mock_sysfs(&[("class/backlight/intel_backlight/brightness", "0\n")]);

    mock.run(|| {
        let dev = Backlight::new("intel_backlight").unwrap();
        dev.write_file("brightness", "800\n").unwrap();
        let val: u64 = dev.parse_file("brightness").unwrap();
        assert_eq!(val, 800);
    });
}

#[test]
fn sys_class_parse_file_invalid_data() {
    use sysfs_wrapper::{Backlight, SysClass};

    let mock = mock_sysfs(&[("class/backlight/intel_backlight/brightness", "abc\n")]);

    mock.run(|| {
        let dev = Backlight::new("intel_backlight").unwrap();
        let err = dev.parse_file::<u64, _>("brightness").unwrap_err();
        assert!(matches!(err, sysfs_wrapper::Error::ParseFailed { .. }));
    });
}

// ── Backlight + Brightness trait ─────────────────────────────────────

#[test]
fn backlight_brightness_read_write() {
    use sysfs_wrapper::{Backlight, Brightness, SysClass};

    let mock = mock_sysfs(&[
        ("class/backlight/intel_backlight/brightness", "500\n"),
        ("class/backlight/intel_backlight/max_brightness", "1000\n"),
    ]);

    mock.run(|| {
        let dev = Backlight::new("intel_backlight").unwrap();
        assert_eq!(dev.brightness().unwrap(), 500);
        assert_eq!(dev.max_brightness().unwrap(), 1000);

        dev.set_brightness(800).unwrap();
        assert_eq!(dev.brightness().unwrap(), 800);
    });
}

#[test]
fn backlight_type_attribute() {
    use sysfs_wrapper::{Backlight, SysClass};

    let mock = mock_sysfs(&[
        ("class/backlight/intel_backlight/brightness", "500\n"),
        ("class/backlight/intel_backlight/type", "firmware\n"),
    ]);

    mock.run(|| {
        let dev = Backlight::new("intel_backlight").unwrap();
        assert_eq!(dev.type_().unwrap(), "firmware");
    });
}

// ── Block ────────────────────────────────────────────────────────────

#[test]
fn block_queue_scheduler_parsing() {
    use sysfs_wrapper::{Block, SysClass};

    let mock = mock_sysfs(&[
        ("class/block/sda/size", "1000\n"),
        ("class/block/sda/queue/scheduler", "[mq-deadline] none\n"),
    ]);

    mock.run(|| {
        let dev = Block::new("sda").unwrap();
        let sched = dev.queue_scheduler().unwrap();
        assert_eq!(sched.active(), "mq-deadline");
        assert_eq!(sched.schedulers(), &["mq-deadline", "none"]);
    });
}

#[test]
fn block_scheduler_constructor() {
    use sysfs_wrapper::BlockScheduler;

    let s = BlockScheduler::new(vec!["bfq".into(), "none".into()], 0);
    assert_eq!(s.active(), "bfq");
    assert_eq!(s.schedulers(), &["bfq", "none"]);
}

#[test]
fn block_partition() {
    use sysfs_wrapper::{Block, SysClass};

    let mock = mock_sysfs(&[("class/block/sda1/partition", "1\n")]);

    mock.run(|| {
        let dev = Block::new("sda1").unwrap();
        assert_eq!(dev.partition().unwrap(), 1);
    });
}

#[test]
fn block_device_attributes() {
    use sysfs_wrapper::{Block, SysClass};

    let mock = mock_sysfs(&[
        ("class/block/sda/size", "976773168\n"),
        ("class/block/sda/ro", "0\n"),
        ("class/block/sda/removable", "0\n"),
        ("class/block/sda/device/model", "SAMSUNG SSD\n"),
        ("class/block/sda/device/vendor", "ATA\n"),
    ]);

    mock.run(|| {
        let dev = Block::new("sda").unwrap();
        assert_eq!(dev.size().unwrap(), 976773168);
        assert_eq!(dev.ro().unwrap(), 0);
        assert_eq!(dev.removable().unwrap(), 0);
        assert_eq!(dev.device_model().unwrap(), "SAMSUNG SSD");
        assert_eq!(dev.device_vendor().unwrap(), "ATA");
    });
}

// ── Net ──────────────────────────────────────────────────────────────

#[test]
fn net_attributes() {
    use sysfs_wrapper::{Net, SysClass};

    let mock = mock_sysfs(&[
        ("class/net/eth0/address", "00:11:22:33:44:55\n"),
        ("class/net/eth0/mtu", "1500\n"),
        ("class/net/eth0/operstate", "up\n"),
        ("class/net/eth0/speed", "1000\n"),
        ("class/net/eth0/duplex", "full\n"),
    ]);

    mock.run(|| {
        let dev = Net::new("eth0").unwrap();
        assert_eq!(dev.address().unwrap(), "00:11:22:33:44:55");
        assert_eq!(dev.mtu().unwrap(), 1500);
        assert_eq!(dev.operstate().unwrap(), "up");
        assert_eq!(dev.speed().unwrap(), 1000);
        assert_eq!(dev.duplex().unwrap(), "full");
    });
}

#[test]
fn net_statistics() {
    use sysfs_wrapper::{Net, SysClass};

    let mock = mock_sysfs(&[
        ("class/net/eth0/statistics/rx_bytes", "123456\n"),
        ("class/net/eth0/statistics/tx_bytes", "654321\n"),
    ]);

    mock.run(|| {
        let dev = Net::new("eth0").unwrap();
        let stats = dev.statistics();
        assert_eq!(stats.rx_bytes().unwrap(), 123456);
        assert_eq!(stats.tx_bytes().unwrap(), 654321);
    });
}

// ── ScsiHost ─────────────────────────────────────────────────────────

#[test]
fn scsi_host_set_link_power_management_policy() {
    use sysfs_wrapper::{ScsiHost, SysClass};

    let mock = mock_sysfs(&[(
        "class/scsi_host/host0/link_power_management_policy",
        "max_performance\n",
    )]);

    mock.run(|| {
        let dev = ScsiHost::new("host0").unwrap();
        let result = dev
            .set_link_power_management_policy(&["med_power_with_dipm", "max_performance"])
            .unwrap();
        assert_eq!(result, "med_power_with_dipm");
    });
}

// ── PciDevice ────────────────────────────────────────────────────────

#[test]
fn pci_device_hex_parsing() {
    use sysfs_wrapper::{PciDevice, SysClass};

    let mock = mock_sysfs(&[
        ("bus/pci/devices/0000:00:02.0/vendor", "0x8086\n"),
        ("bus/pci/devices/0000:00:02.0/device", "0x5916\n"),
        ("bus/pci/devices/0000:00:02.0/class", "0x030000\n"),
        ("bus/pci/devices/0000:00:02.0/revision", "0x02\n"),
    ]);

    mock.run(|| {
        let dev = PciDevice::new("0000:00:02.0").unwrap();
        assert_eq!(dev.vendor().unwrap(), 0x8086);
        assert_eq!(dev.device().unwrap(), 0x5916);
        assert_eq!(dev.class().unwrap(), 0x030000);
        assert_eq!(dev.revision().unwrap(), 0x02);
    });
}

// ── HwMon ────────────────────────────────────────────────────────────

#[test]
fn hwmon_fan_input() {
    use sysfs_wrapper::{HwMon, SysClass};

    let mock = mock_sysfs(&[
        ("class/hwmon/hwmon0/name", "nct6798\n"),
        ("class/hwmon/hwmon0/fan1_input", "1200\n"),
        ("class/hwmon/hwmon0/fan1_label", "CPU Fan\n"),
    ]);

    mock.run(|| {
        let hw = HwMon::new("hwmon0").unwrap();
        assert_eq!(hw.name().unwrap(), "nct6798");

        let fan = hw.fan(1).unwrap();
        assert_eq!(fan.input().unwrap(), 1200);
        assert_eq!(fan.label().unwrap(), "CPU Fan");
    });
}

#[test]
fn hwmon_temp_types() {
    use sysfs_wrapper::{HwMon, SysClass};

    let mock = mock_sysfs(&[
        ("class/hwmon/hwmon0/temp1_input", "-5000\n"),
        ("class/hwmon/hwmon0/temp1_crit", "100000\n"),
    ]);

    mock.run(|| {
        let hw = HwMon::new("hwmon0").unwrap();
        let temp = hw.temp(1).unwrap();
        // input is in millidegrees Celsius
        assert_eq!(temp.input().unwrap(), -5000);
        assert_eq!(temp.crit().unwrap(), 100000);
    });
}

#[test]
fn hwmon_pwm_mode() {
    use sysfs_wrapper::{HwMon, SysClass};

    let mock = mock_sysfs(&[
        ("class/hwmon/hwmon0/pwm1", "128\n"),
        ("class/hwmon/hwmon0/pwm1_enable", "1\n"),
        ("class/hwmon/hwmon0/pwm1_mode", "0\n"),
    ]);

    mock.run(|| {
        let hw = HwMon::new("hwmon0").unwrap();
        let pwm = hw.pwm(1).unwrap();
        assert_eq!(pwm.input().unwrap(), 128);
        assert_eq!(pwm.enable().unwrap(), 1);
        assert_eq!(pwm.mode().unwrap(), 0);
    });
}

// ── DmiId ────────────────────────────────────────────────────────────

#[test]
fn dmi_id_attributes() {
    use sysfs_wrapper::DmiId;

    let mock = mock_sysfs(&[
        ("class/dmi/id/bios_vendor", "American Megatrends Inc.\n"),
        ("class/dmi/id/bios_version", "2.30\n"),
        ("class/dmi/id/product_name", "Pop!_OS Machine\n"),
        ("class/dmi/id/sys_vendor", "System76\n"),
    ]);

    mock.run(|| {
        let dmi = DmiId::new().unwrap();
        assert_eq!(dmi.bios_vendor().unwrap(), "American Megatrends Inc.");
        assert_eq!(dmi.bios_version().unwrap(), "2.30");
        assert_eq!(dmi.product_name().unwrap(), "Pop!_OS Machine");
        assert_eq!(dmi.sys_vendor().unwrap(), "System76");
    });
}

#[test]
fn dmi_id_new_with_missing_dir_returns_error() {
    use sysfs_wrapper::DmiId;

    // When the root has no dmi/id directory
    let mock = mock_sysfs(&[]);

    mock.run(|| {
        let err = DmiId::new().unwrap_err();
        assert!(matches!(err, sysfs_wrapper::Error::InvalidEntry { .. }));
    });
}

// ── RuntimePowerManagement ───────────────────────────────────────────

#[test]
fn runtime_pm_string_mapping() {
    use sysfs_wrapper::RuntimePowerManagement;

    assert_eq!(<&'static str>::from(RuntimePowerManagement::On), "auto");
    assert_eq!(<&'static str>::from(RuntimePowerManagement::Off), "on");
}

// ── Leds ─────────────────────────────────────────────────────────────

#[test]
fn leds_iter_keyboards_filters_correctly() {
    use sysfs_wrapper::{Leds, SysClass};

    let mock = mock_sysfs(&[
        ("class/leds/input3::numlock/brightness", "1\n"),
        ("class/leds/input3::kbd_backlight/brightness", "100\n"),
        ("class/leds/tpacpi::power/brightness", "0\n"),
    ]);

    mock.run(|| {
        let keyboards: Vec<_> = Leds::iter_keyboards().filter_map(|r| r.ok()).collect();
        assert_eq!(keyboards.len(), 1);
        assert!(keyboards[0].id().contains("kbd_backlight"));
    });
}
