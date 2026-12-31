//! The game controllers a Mac has, read as HID devices.
//!
//! gilrs reads pads through the same IOKit, but passes on neither their
//! reports nor what they say of themselves. Omoio needs both:
//!
//! - The SDL in each emulator switches a PlayStation or Switch pad to its full
//!   reports, which gilrs can't read (sony_pad.rs, switch_pro.rs). Nothing
//!   between the pad and Omoio reads them, as the kernel's drivers do on Linux.
//! - Cemu knows a pad by the GUID SDL makes from its strings and version
//!   (backends/cemu/sdl.rs), and gilrs knows an Xbox pad only by the versions
//!   on its list (pads.rs, `mac_mapping`).
//!
//! It only listens: a pad is opened shared and sent nothing. Reading a game
//! controller asks the player for no permission, unlike a keyboard or mouse.

use objc2_core_foundation::{kCFRunLoopDefaultMode, CFArray, CFDictionary, CFNumber, CFRetained, CFRunLoop, CFString};
use objc2_io_kit::{
    kHIDPage_GenericDesktop, kHIDUsage_GD_GamePad, kHIDUsage_GD_Joystick, kHIDUsage_GD_MultiAxisController,
    kIOHIDDeviceUsageKey, kIOHIDDeviceUsagePageKey, kIOHIDManufacturerKey, kIOHIDOptionsTypeNone, kIOHIDProductIDKey,
    kIOHIDProductKey, kIOHIDTransportKey, kIOHIDVendorIDKey, kIOHIDVersionNumberKey, kIOReturnSuccess, IOHIDDevice,
    IOHIDManager, IOHIDReportType, IOReturn,
};
use std::ffi::{c_void, CStr};
use std::ptr::NonNull;
use std::sync::{Mutex, MutexGuard, OnceLock, PoisonError};

/// A game controller, by what it says of itself.
#[derive(Debug, Clone, PartialEq)]
pub struct Device {
    pub vendor: u16,
    pub product: u16,
    pub version: u16,
    pub manufacturer: Option<String>,
    pub name: Option<String>,
    pub bluetooth: bool,
    /// Whether macOS' own GameController framework takes it, through which SDL
    /// then reads it unless one of its HID drivers does
    /// (`IOS_SupportedHIDDevice`, SDL_mfijoystick.m).
    pub apple_reads: bool,
}

/// The pads plugged in, in the order found, each by where its IOHIDDevice is,
/// which stays the same until it is gone.
static DEVICES: Mutex<Vec<(usize, Device)>> = Mutex::new(Vec::new());

fn lock() -> MutexGuard<'static, Vec<(usize, Device)>> {
    DEVICES.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Every game controller plugged in, in the order found.
pub fn devices() -> Vec<Device> {
    watch();
    lock().iter().map(|(_, device)| device.clone()).collect()
}

/// Starts looking for pads and reading them, once.
pub fn watch() {
    static STARTED: OnceLock<()> = OnceLock::new();
    STARTED.get_or_init(|| {
        std::thread::spawn(run);
    });
}

/// Every manager's callbacks come on the thread whose run loop it is on, so
/// this thread is theirs for as long as Omoio runs.
fn run() {
    let manager = IOHIDManager::new(None, kIOHIDOptionsTypeNone);
    let usages = [kHIDUsage_GD_Joystick, kHIDUsage_GD_GamePad, kHIDUsage_GD_MultiAxisController];
    let kinds = CFArray::from_retained_objects(&usages.map(matching));
    let (Some(run_loop), Some(mode)) = (CFRunLoop::current(), (unsafe { kCFRunLoopDefaultMode })) else { return };
    // The dictionaries are of the kind asked for, the callbacks take no
    // context, and the run loop is this thread's own.
    unsafe {
        manager.set_device_matching_multiple(Some(kinds.as_opaque()));
        manager.register_device_matching_callback(Some(arrived), std::ptr::null_mut());
        manager.register_device_removal_callback(Some(left), std::ptr::null_mut());
        manager.register_input_report_callback(Some(reported), std::ptr::null_mut());
        manager.schedule_with_run_loop(&run_loop, mode);
    }
    // A pad that can't be opened now is still listed.
    let opened = manager.open(kIOHIDOptionsTypeNone);
    if opened != kIOReturnSuccess {
        crate::omoio_log::line(&format!("Couldn't open every game controller ({opened:#x})"));
    }
    CFRunLoop::run();
}

fn key(name: &CStr) -> CFRetained<CFString> {
    CFString::from_str(&name.to_string_lossy())
}

fn matching(usage: u32) -> CFRetained<CFDictionary<CFString, CFNumber>> {
    let number = |value: u32| CFNumber::new_i32(value as i32);
    CFDictionary::from_slices(
        &[&*key(kIOHIDDeviceUsagePageKey), &*key(kIOHIDDeviceUsageKey)],
        &[&*number(kHIDPage_GenericDesktop), &*number(usage)],
    )
}

fn number(device: &IOHIDDevice, name: &CStr) -> u16 {
    let found = device.property(&key(name)).and_then(|value| value.downcast::<CFNumber>().ok());
    // SDL keeps the low 16 bits of each too.
    found.and_then(|value| value.as_i32()).unwrap_or(0) as u16
}

fn text(device: &IOHIDDevice, name: &CStr) -> Option<String> {
    device.property(&key(name)).and_then(|value| value.downcast::<CFString>().ok()).map(|value| value.to_string())
}

#[link(name = "GameController", kind = "framework")]
extern "C" {}

fn apple_reads(device: &IOHIDDevice) -> bool {
    // A class method that only looks at the device. There since macOS 11.
    unsafe { objc2::msg_send![objc2::class!(GCController), supportsHIDDevice: device] }
}

fn describe(device: &IOHIDDevice) -> Device {
    Device {
        vendor: number(device, kIOHIDVendorIDKey),
        product: number(device, kIOHIDProductIDKey),
        version: number(device, kIOHIDVersionNumberKey),
        manufacturer: text(device, kIOHIDManufacturerKey),
        name: text(device, kIOHIDProductKey),
        // "Bluetooth" or "Bluetooth Low Energy".
        bluetooth: text(device, kIOHIDTransportKey).is_some_and(|transport| transport.starts_with("Bluetooth")),
        apple_reads: apple_reads(device),
    }
}

unsafe extern "C-unwind" fn arrived(_: *mut c_void, _: IOReturn, _: *mut c_void, device: NonNull<IOHIDDevice>) {
    let id = device.as_ptr() as usize;
    let found = describe(unsafe { device.as_ref() });
    let mut devices = lock();
    if devices.iter().any(|(known, _)| *known == id) {
        return;
    }
    if found.vendor == crate::sony_pad::SONY {
        crate::sony_pad::arrived(id, found.product, found.bluetooth);
    } else if crate::switch_pro::reads(found.vendor, found.product) {
        crate::switch_pro::arrived(id);
    }
    devices.push((id, found));
}

unsafe extern "C-unwind" fn left(_: *mut c_void, _: IOReturn, _: *mut c_void, device: NonNull<IOHIDDevice>) {
    let id = device.as_ptr() as usize;
    lock().retain(|(known, _)| *known != id);
    crate::sony_pad::left(id);
    crate::switch_pro::left(id);
}

/// One report, its id first, as Windows gives it, but no longer than the pad
/// sent it.
unsafe extern "C-unwind" fn reported(
    _: *mut c_void,
    result: IOReturn,
    sender: *mut c_void,
    _: IOHIDReportType,
    _: u32,
    report: NonNull<u8>,
    length: isize,
) {
    if result != kIOReturnSuccess {
        return;
    }
    let report = unsafe { std::slice::from_raw_parts(report.as_ptr(), usize::try_from(length).unwrap_or(0)) };
    let id = sender as usize;
    crate::sony_pad::report(id, report);
    crate::switch_pro::report(id, report);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// On a Mac with no pad, the framework, the run loop and the callbacks
    /// still have to start.
    #[test]
    fn the_macs_pads_are_looked_for() {
        watch();
        std::thread::sleep(std::time::Duration::from_millis(500));
        for device in devices() {
            assert_ne!(device.vendor, 0, "{device:?}");
        }
    }
}
