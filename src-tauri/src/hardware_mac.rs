//! The graphics card, the screen and the battery of a Mac.

use super::Power;
use crate::core::types::{DisplayInfo, GpuInfo};
use std::process::Command;

/// Apple's number among the makers of PCI devices.
const APPLE: u32 = 0x106b;

fn sysctl(name: &str) -> Option<String> {
    let out = Command::new("/usr/sbin/sysctl").args(["-n", name]).output().ok()?;
    out.status.success().then(|| String::from_utf8_lossy(&out.stdout).trim().to_string()).filter(|text| !text.is_empty())
}

/// An Apple chip's own graphics, which has the name of the chip and shares the
/// Mac's memory.
pub fn detect_gpu_found() -> Option<GpuInfo> {
    Some(GpuInfo { name: sysctl("machdep.cpu.brand_string")?, vendor_id: APPLE, dedicated_memory_bytes: 0 })
}

pub fn monitor_rate(at: Option<(i32, i32)>) -> Option<u32> {
    let monitors = crate::x11::monitors();
    let on = monitors.iter().find(|monitor| at == Some((monitor.area.left, monitor.area.top)));
    on.or_else(|| monitors.first()).map(|monitor| monitor.refresh_hz).filter(|&rate| rate > 0)
}

pub fn shares_memory() -> Option<bool> {
    Some(true)
}

pub fn power() -> Power {
    let said = |arguments: &[&str]| {
        let out = Command::new("/usr/bin/pmset").args(arguments).output();
        out.map(|out| String::from_utf8_lossy(&out.stdout).into_owned()).unwrap_or_default()
    };
    power_of(&said(&["-g", "batt"]), &said(&["-g"]))
}

fn power_of(battery: &str, settings: &str) -> Power {
    let saving = settings.lines().any(|line| {
        let mut words = line.split_whitespace();
        words.next() == Some("lowpowermode") && words.next() == Some("1")
    });
    Power { on_battery: battery.contains("'Battery Power'"), saving }
}

pub fn detect_display(_device: Option<&str>) -> Option<DisplayInfo> {
    let monitor = *crate::x11::monitors().first()?;
    Some(DisplayInfo {
        width: (monitor.area.right - monitor.area.left) as u32,
        height: (monitor.area.bottom - monitor.area.top) as u32,
        refresh_hz: monitor.refresh_hz,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_battery_and_low_power_mode_are_read_from_pmset() {
        let on = "Now drawing from 'Battery Power'\n -InternalBattery-0 (id=1)\t80%; discharging;";
        assert_eq!(power_of(on, " lowpowermode         1\n"), Power { on_battery: true, saving: true });
        let off = "Now drawing from 'AC Power'\n";
        assert_eq!(power_of(off, " lowpowermode         0\n"), Power::default());
    }
}
