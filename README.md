# sysfs-wrapper

Typed Rust wrappers for Linux sysfs entries under `/sys/class/` and `/sys/bus/`.

Each struct wraps a specific sysfs device directory and exposes kernel attributes
as typed methods. Discovery methods enumerate devices in a class.

Based on the original [sysfs-class](https://github.com/pop-os/sysfs-class) by System76, MIT licensed.

## Supported classes

| Struct | Sysfs path | Description |
|--------|------------|-------------|
| `Backlight` | `/sys/class/backlight/<name>/` | Backlight brightness control |
| `Block` | `/sys/class/block/<name>/` | Block device attributes |
| `DmiId` | `/sys/class/dmi/id/` | DMI/SMBIOS identifiers |
| `HwMon` | `/sys/class/hwmon/<name>/` | Hardware monitoring (fan, PWM, temp) |
| `Leds` | `/sys/class/leds/<name>/` | LED brightness control |
| `Net` | `/sys/class/net/<name>/` | Network interface attributes |
| `PciDevice` | `/sys/bus/pci/devices/<addr>/` | PCI device attributes |
| `PciDriver` | `/sys/bus/pci/drivers/<name>/` | PCI driver bind/unbind |
| `ScsiHost` | `/sys/class/scsi_host/<name>/` | SCSI host parameters |

## Usage

```rust
use sysfs_wrapper::{SysClass, Backlight, Brightness};

// List all backlight devices
for dev in Backlight::all()? {
    println!("{}: brightness {}/{}",
        dev.id(),
        dev.brightness()?,
        dev.max_brightness()?,
    );
}
```

```rust
use sysfs_wrapper::{SysClass, HwMon};

// Read hardware monitoring sensors
for hw in HwMon::all()? {
    println!("{}: {}", hw.id(), hw.name()?);
    for fan_id in 1..=4 {
        if let Ok(fan) = hw.fan(fan_id) {
            println!("  fan {}: {} RPM", fan_id, fan.input()?);
        }
    }
}
```

## Testing

Set `SYSFS_CLASS_ROOT` to redirect sysfs lookups to a mock filesystem tree:

```bash
SYSFS_CLASS_ROOT=/tmp/mock-sysfs cargo test
```

## Minimum supported Rust version

Rust 1.85 (edition 2024).

## License

MIT — see [LICENSE](LICENSE).
