//! The Mac's answer to x11.rs, with the same names, so the code that finds,
//! watches and asks things of windows is shared with Linux.
//!
//! A window is its number in the window server, as `isize`, and 0 is none.
//! Which windows there are, whose and where comes from the window server and
//! needs no permission. Its title needs Screen Recording there, so it is asked
//! of the program itself through the Accessibility API, as is everything that
//! changes a window. The player allows that once, under Privacy & Security.
//! Without it nothing here fails: a change isn't made, and says so.
//!
//! A Mac has no way to take the frame off another program's window, to own it
//! or to put it at a level of its own. Those answer false, and a game plays in
//! its emulator's own window (backends/rpcs3/overlay_mac.rs).
//!
//! Places are in points, from the top left of the main screen.

use crate::win_types::RECT;
use core_foundation::array::CFArray;
use core_foundation::base::{CFType, CFTypeRef, TCFType};
use core_foundation::boolean::CFBoolean;
use core_foundation::dictionary::CFDictionary;
use core_foundation::number::CFNumber;
use core_foundation::string::{CFString, CFStringRef};
use std::ffi::c_void;

#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
pub struct CGPoint {
    pub x: f64,
    pub y: f64,
}

#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
pub struct CGSize {
    pub width: f64,
    pub height: f64,
}

#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
struct CGRect {
    origin: CGPoint,
    size: CGSize,
}

/// `kAXValueCGPointType` and `kAXValueCGSizeType` (AXValue.h).
const AX_POINT: u32 = 1;
const AX_SIZE: u32 = 2;

#[link(name = "ApplicationServices", kind = "framework")]
extern "C" {
    fn AXIsProcessTrusted() -> u8;
    fn AXUIElementCreateApplication(pid: i32) -> CFTypeRef;
    fn AXUIElementCopyAttributeValue(element: CFTypeRef, name: CFStringRef, value: *mut CFTypeRef) -> i32;
    fn AXUIElementSetAttributeValue(element: CFTypeRef, name: CFStringRef, value: CFTypeRef) -> i32;
    fn AXUIElementPerformAction(element: CFTypeRef, name: CFStringRef) -> i32;
    fn AXUIElementSetMessagingTimeout(element: CFTypeRef, seconds: f32) -> i32;
    fn AXValueCreate(kind: u32, value: *const c_void) -> CFTypeRef;
    /// The window server's number of an accessibility window. Apple has not
    /// written it down, but it has been there since 10.6 and window managers
    /// for the Mac rely on it.
    fn _AXUIElementGetWindow(element: CFTypeRef, window: *mut u32) -> i32;
}

#[link(name = "CoreGraphics", kind = "framework")]
extern "C" {
    fn CGWindowListCopyWindowInfo(options: u32, relative_to: u32) -> CFTypeRef;
    fn CGEventSourceKeyState(source: i32, key: u16) -> bool;
    fn CGEventSourceButtonState(source: i32, button: u32) -> bool;
    fn CGEventCreate(source: *const c_void) -> CFTypeRef;
    fn CGEventGetLocation(event: CFTypeRef) -> CGPoint;
    fn CGEventCreateKeyboardEvent(source: *const c_void, key: u16, down: bool) -> CFTypeRef;
    fn CGEventCreateMouseEvent(source: *const c_void, kind: u32, at: CGPoint, button: u32) -> CFTypeRef;
    fn CGEventPost(tap: u32, event: CFTypeRef);
    fn CGEventPostToPid(pid: i32, event: CFTypeRef);
    fn CGWarpMouseCursorPosition(to: CGPoint) -> i32;
    fn CGGetActiveDisplayList(most: u32, displays: *mut u32, found: *mut u32) -> i32;
    fn CGMainDisplayID() -> u32;
    fn CGDisplayBounds(display: u32) -> CGRect;
    fn CGDisplayCopyDisplayMode(display: u32) -> CFTypeRef;
    fn CGDisplayModeGetRefreshRate(mode: CFTypeRef) -> f64;
}

/// `kCGWindowListExcludeDesktopElements`, and only what is on the screen.
const ALL: u32 = 1 << 4;
const ON_SCREEN: u32 = 1;
/// `kCGEventSourceStateCombinedSessionState`.
const SESSION: i32 = 0;

/// What the window server says of one window.
struct Listed {
    id: isize,
    pid: u32,
    layer: i64,
    owner: String,
    area: RECT,
}

fn number(from: &CFDictionary<CFString, CFType>, key: &'static str) -> Option<f64> {
    from.find(CFString::from_static_string(key))?.downcast::<CFNumber>()?.to_f64()
}

/// The windows, the one in front first.
fn listed(options: u32) -> Vec<Listed> {
    // SAFETY: takes two numbers and gives an array that is the caller's, or null.
    let array: CFArray<CFDictionary<CFString, CFType>> = unsafe {
        let array = CGWindowListCopyWindowInfo(options, 0);
        if array.is_null() {
            return Vec::new();
        }
        CFArray::wrap_under_create_rule(array.cast())
    };
    array
        .iter()
        .filter_map(|window| {
            let bounds = window.find(CFString::from_static_string("kCGWindowBounds"))?.downcast::<CFDictionary>()?;
            // SAFETY: the window server's own dictionary of names and numbers.
            let bounds: CFDictionary<CFString, CFType> =
                unsafe { CFDictionary::wrap_under_get_rule(bounds.as_concrete_TypeRef()) };
            let (left, top) = (number(&bounds, "X")? as i32, number(&bounds, "Y")? as i32);
            Some(Listed {
                id: number(&window, "kCGWindowNumber")? as isize,
                pid: number(&window, "kCGWindowOwnerPID")? as u32,
                layer: number(&window, "kCGWindowLayer")? as i64,
                owner: window
                    .find(CFString::from_static_string("kCGWindowOwnerName"))
                    .and_then(|name| name.downcast::<CFString>())
                    .map(|name| name.to_string())
                    .unwrap_or_default(),
                area: RECT {
                    left,
                    top,
                    right: left + number(&bounds, "Width")? as i32,
                    bottom: top + number(&bounds, "Height")? as i32,
                },
            })
        })
        .collect()
}

fn one(window: isize) -> Option<Listed> {
    (window != 0).then(|| listed(ALL).into_iter().find(|listed| listed.id == window)).flatten()
}

/// Whether the player lets Omoio work other programs' windows.
pub fn trusted() -> bool {
    // SAFETY: takes nothing and answers yes or no.
    unsafe { AXIsProcessTrusted() != 0 }
}

/// An accessibility element: a program, or a window or widget of one.
#[derive(Clone)]
struct Element(CFType);

impl Element {
    fn program(pid: u32) -> Option<Element> {
        let pid = i32::try_from(pid).ok().filter(|&pid| pid > 0 && trusted())?;
        // SAFETY: gives an element that is the caller's, for any pid.
        let element = unsafe { CFType::wrap_under_create_rule(AXUIElementCreateApplication(pid)) };
        // A program that hangs is given up on soon.
        unsafe { AXUIElementSetMessagingTimeout(element.as_CFTypeRef(), 1.0) };
        Some(Element(element))
    }

    fn get(&self, name: &'static str) -> Option<CFType> {
        let name = CFString::from_static_string(name);
        let mut value: CFTypeRef = std::ptr::null();
        // SAFETY: both are held for the call, and the value is the caller's.
        let done = unsafe { AXUIElementCopyAttributeValue(self.0.as_CFTypeRef(), name.as_concrete_TypeRef(), &mut value) };
        (done == 0 && !value.is_null()).then(|| unsafe { CFType::wrap_under_create_rule(value) })
    }

    fn set(&self, name: &'static str, value: &CFType) -> bool {
        let name = CFString::from_static_string(name);
        // SAFETY: all three are held for the call.
        unsafe { AXUIElementSetAttributeValue(self.0.as_CFTypeRef(), name.as_concrete_TypeRef(), value.as_CFTypeRef()) == 0 }
    }

    fn act(&self, name: &'static str) -> bool {
        let name = CFString::from_static_string(name);
        // SAFETY: both are held for the call.
        unsafe { AXUIElementPerformAction(self.0.as_CFTypeRef(), name.as_concrete_TypeRef()) == 0 }
    }

    fn yes(&self, name: &'static str) -> bool {
        self.get(name).and_then(|value| value.downcast::<CFBoolean>()).is_some_and(bool::from)
    }

    fn text(&self, name: &'static str) -> Option<String> {
        self.get(name)?.downcast::<CFString>().map(|text| text.to_string())
    }

    fn windows(&self) -> Vec<Element> {
        let Some(windows) = self.get("AXWindows").and_then(|value| value.downcast::<CFArray>()) else {
            return Vec::new();
        };
        // SAFETY: AXWindows holds elements, which are kept by the array.
        windows.iter().map(|window| Element(unsafe { CFType::wrap_under_get_rule((*window).cast()) })).collect()
    }

    fn id(&self) -> Option<isize> {
        let mut id = 0;
        // SAFETY: fills in the number given.
        (unsafe { _AXUIElementGetWindow(self.0.as_CFTypeRef(), &mut id) } == 0).then_some(id as isize)
    }

    fn of(window: isize) -> Option<Element> {
        Element::program(pid_of(window))?.windows().into_iter().find(|element| element.id() == Some(window))
    }
}

fn program_of(window: isize) -> Option<Element> {
    Element::program(pid_of(window))
}

fn flag(on: bool) -> CFType {
    CFBoolean::from(on).as_CFType()
}

/// Every program's ordinary windows, shown or hidden, the one in front first.
pub fn all_windows() -> Vec<isize> {
    listed(ALL).into_iter().map(|window| window.id).collect()
}

/// The windows of one process.
pub fn windows_of(pid: u32) -> Vec<isize> {
    listed(ALL).into_iter().filter(|window| window.pid == pid).map(|window| window.id).collect()
}

/// The process a window belongs to, 0 when it isn't known.
pub fn pid_of(window: isize) -> u32 {
    one(window).map_or(0, |window| window.pid)
}

pub fn title(window: isize) -> String {
    Element::of(window).and_then(|window| window.text("AXTitle")).unwrap_or_default()
}

/// How big a window has to be for a game to play in it. An emulator's messages
/// are smaller.
const GAMES_SIZE: (i32, i32) = (400, 300);

/// Whether a window is one a game could play in, by what the window server
/// says without the permission its title needs: an ordinary window on the
/// screen that is bigger than a message.
pub fn sized_for_a_game(window: isize) -> bool {
    listed(ALL | ON_SCREEN).iter().any(|listed| listed.id == window && fits_a_game(listed.layer, &listed.area))
}

fn fits_a_game(layer: i64, area: &RECT) -> bool {
    layer == 0 && area.right - area.left >= GAMES_SIZE.0 && area.bottom - area.top >= GAMES_SIZE.1
}

/// The name of the program the window is one of.
pub fn class(window: isize) -> String {
    one(window).map(|window| window.owner).unwrap_or_default()
}

/// What a window is, by the level it is at.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(dead_code)]
pub enum Kind {
    Popup,
    Desktop,
    Other,
}

pub fn kind(window: isize) -> Kind {
    // CGWindowLevel.h: the Dock is at 20, the menu bar at 24 and its extras at
    // 25, and a menu that is open at 101.
    match one(window).map_or(0, |window| window.layer) {
        101 => Kind::Popup,
        layer if layer < 0 || (20..=25).contains(&layer) => Kind::Desktop,
        _ => Kind::Other,
    }
}

pub fn exists(window: isize) -> bool {
    one(window).is_some()
}

/// Whether the window is there to be seen: neither minimised nor hidden with
/// its program. One on another desktop, as a full screen game is after a swipe,
/// is. Without the permission, whether it is on this one.
pub fn visible(window: isize) -> bool {
    if !trusted() {
        return listed(ALL | ON_SCREEN).iter().any(|listed| listed.id == window);
    }
    Element::of(window).is_some_and(|element| {
        !element.yes("AXMinimized") && !program_of(window).is_some_and(|program| program.yes("AXHidden"))
    })
}

pub fn is_managed(window: isize) -> bool {
    visible(window)
}

pub fn minimised(window: isize) -> bool {
    Element::of(window).is_some_and(|window| window.yes("AXMinimized"))
}

pub fn geometry(window: isize) -> Option<RECT> {
    one(window).map(|window| window.area)
}

pub fn move_resize(window: isize, left: i32, top: i32, width: i32, height: i32) -> bool {
    if width <= 0 || height <= 0 {
        return false;
    }
    let Some(element) = Element::of(window) else {
        return false;
    };
    let at = CGPoint { x: f64::from(left), y: f64::from(top) };
    let size = CGSize { width: f64::from(width), height: f64::from(height) };
    // SAFETY: each kind goes with its own struct, copied during the call.
    let (at, size) = unsafe {
        (
            CFType::wrap_under_create_rule(AXValueCreate(AX_POINT, std::ptr::from_ref(&at).cast())),
            CFType::wrap_under_create_rule(AXValueCreate(AX_SIZE, std::ptr::from_ref(&size).cast())),
        )
    };
    element.set("AXPosition", &at) && element.set("AXSize", &size)
}

/// Hides or shows the whole program, which is how a Mac takes a window away
/// and brings it back as it was, full screen too.
pub fn show(window: isize) -> bool {
    program_of(window).is_some_and(|program| program.set("AXHidden", &flag(false)))
}

pub fn hide(window: isize) -> bool {
    program_of(window).is_some_and(|program| program.set("AXHidden", &flag(true)))
}

pub fn minimise(window: isize) -> bool {
    Element::of(window).is_some_and(|window| window.set("AXMinimized", &flag(true)))
}

pub fn restore(window: isize) -> bool {
    Element::of(window).is_some_and(|window| window.set("AXMinimized", &flag(false))) && activate(window)
}

/// Puts a window in front with the keyboard, and says whether it is in front
/// shortly afterwards.
pub fn activate(window: isize) -> bool {
    use objc2_app_kit::{NSApplicationActivationOptions, NSRunningApplication};
    let Ok(pid) = i32::try_from(pid_of(window)) else {
        return false;
    };
    let Some(program) = NSRunningApplication::runningApplicationWithProcessIdentifier(pid).filter(|_| pid > 0) else {
        return false;
    };
    if let Some(element) = Element::of(window) {
        element.act("AXRaise");
    }
    program.activateWithOptions(NSApplicationActivationOptions::ActivateAllWindows);
    for _ in 0..25 {
        if active_window() == window {
            return true;
        }
        std::thread::sleep(std::time::Duration::from_millis(4));
    }
    false
}

/// Hands the front from `from`, which has it now, to `window`.
pub fn request_activation(window: isize, from: isize) -> bool {
    from != 0 && active_window() == from && activate(window)
}

/// The window in front, 0 for none: the first of the program that is.
pub fn active_window() -> isize {
    let Some(front) = objc2_app_kit::NSWorkspace::sharedWorkspace().frontmostApplication() else {
        return 0;
    };
    let pid = front.processIdentifier() as u32;
    listed(ALL | ON_SCREEN).into_iter().find(|window| window.pid == pid && window.layer < 20).map_or(0, |window| window.id)
}

/// A Mac doesn't say which window another one belongs to.
pub fn owner(_window: isize) -> Option<isize> {
    None
}

pub fn set_decorated(_window: isize, _on: bool) -> bool {
    false
}

pub fn set_skip_taskbar(_window: isize, _on: bool) -> bool {
    false
}

pub fn is_above(window: isize) -> bool {
    one(window).is_some_and(|window| window.layer > 0)
}

pub fn is_modal(window: isize) -> bool {
    Element::of(window).is_some_and(|window| window.yes("AXModal"))
}

pub fn set_fullscreen(window: isize, on: bool) -> bool {
    Element::of(window).is_some_and(|window| window.set("AXFullScreen", &flag(on)))
}

pub fn is_fullscreen(window: isize) -> bool {
    Element::of(window).is_some_and(|window| window.yes("AXFullScreen"))
}

/// Another program's window can't be made see-through or unclickable, so one
/// kept open out of sight is minimised.
pub fn set_unseen(window: isize, on: bool) -> bool {
    Element::of(window).is_some_and(|window| window.set("AXMinimized", &flag(on)))
}

pub fn is_unseen(window: isize) -> bool {
    minimised(window)
}

/// Presses the window's own close button.
pub fn close(window: isize) -> bool {
    Element::of(window)
        .and_then(|window| window.get("AXCloseButton"))
        .is_some_and(|button| Element(button).act("AXPress"))
}

/// A key going down and up, sent to the window's program whether or not it is
/// in front.
pub fn send_key(window: isize, keysym: u32) -> bool {
    let (Some(key), Ok(pid)) = (crate::keys::mac_of_keysym(keysym), i32::try_from(pid_of(window))) else {
        return false;
    };
    pid > 0
        && trusted()
        && [true, false].into_iter().all(|down| {
            // SAFETY: the event is the caller's, and is let go of after it is sent.
            unsafe {
                let event = CGEventCreateKeyboardEvent(std::ptr::null(), key, down);
                if event.is_null() {
                    return false;
                }
                let event = CFType::wrap_under_create_rule(event);
                CGEventPostToPid(pid, event.as_CFTypeRef());
            }
            true
        })
}

/// `kCGHIDEventTap`: as if it came from the keyboard or mouse itself.
const HARDWARE: u32 = 0;

/// A key going down or up as if pressed on the keyboard, for whichever window
/// has the keyboard.
pub fn fake_key(keysym: u32, down: bool) -> bool {
    let Some(key) = crate::keys::mac_of_keysym(keysym) else {
        return false;
    };
    // SAFETY: gives an event that is the caller's, or null.
    trusted() && post(unsafe { CGEventCreateKeyboardEvent(std::ptr::null(), key, down) })
}

/// The right button going down and up where the pointer is.
pub fn fake_right_click() -> bool {
    // CGEventTypes.h: the right button going down and up, and its number.
    const DOWN: u32 = 3;
    const UP: u32 = 4;
    const RIGHT: u32 = 1;
    let Some(at) = pointer() else {
        return false;
    };
    let at = CGPoint { x: f64::from(at.x), y: f64::from(at.y) };
    // SAFETY: gives an event that is the caller's, or null.
    trusted() && [DOWN, UP].into_iter().all(|kind| post(unsafe { CGEventCreateMouseEvent(std::ptr::null(), kind, at, RIGHT) }))
}

/// Sends an event and lets go of it.
fn post(event: CFTypeRef) -> bool {
    if event.is_null() {
        return false;
    }
    // SAFETY: the event is ours, and is let go of after it is sent.
    unsafe {
        let event = CFType::wrap_under_create_rule(event);
        CGEventPost(HARDWARE, event.as_CFTypeRef());
    }
    true
}

/// Another program's window keeps its own title.
pub fn set_title(_window: isize, _title: &str) -> bool {
    false
}

/// What a program draws inside its window isn't told to others.
pub fn has_shown_child(_window: isize) -> bool {
    false
}

/// These are X's names, and no window here has them.
pub fn has_state(_window: isize, _name: &str) -> bool {
    false
}

/// A Mac can't be told that a window has the keyboard when it hasn't.
pub fn send_focus(_window: isize, _on: bool) -> bool {
    false
}

/// Whether the key with this keysym is held down now.
pub fn key_down(keysym: u32) -> bool {
    crate::keys::mac_of_keysym(keysym).is_some_and(mac_key_down)
}

/// Whether the key with this Mac key code is held down now.
pub fn mac_key_down(key: u16) -> bool {
    // SAFETY: takes two numbers and answers yes or no.
    unsafe { CGEventSourceKeyState(SESSION, key) }
}

/// A tap between two looks isn't heard on a Mac, which would take the Input
/// Monitoring permission.
pub fn key_pressed_since(_keysym: u32) -> bool {
    false
}

/// Whether a button of the mouse is down: 0 left, 1 right, 2 the middle, and
/// 3 and 4 the ones at the side.
pub fn button_down(button: u32) -> bool {
    // SAFETY: takes two numbers and answers yes or no.
    unsafe { CGEventSourceButtonState(SESSION, button) }
}

/// Where the pointer is, and which of the mouse's buttons are down.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Pointer {
    pub x: i32,
    pub y: i32,
    pub left: bool,
    pub right: bool,
}

pub fn pointer() -> Option<Pointer> {
    // SAFETY: an event of no kind, which holds where the pointer is. It is the
    // caller's to let go of.
    let at = unsafe {
        let event = CGEventCreate(std::ptr::null());
        if event.is_null() {
            return None;
        }
        CGEventGetLocation(CFType::wrap_under_create_rule(event).as_CFTypeRef())
    };
    Some(Pointer { x: at.x as i32, y: at.y as i32, left: button_down(0), right: button_down(1) })
}

pub fn move_pointer(left: i32, top: i32) -> bool {
    // SAFETY: takes a place and gives a number.
    unsafe { CGWarpMouseCursorPosition(CGPoint { x: f64::from(left), y: f64::from(top) }) == 0 }
}

/// The part of the screen the pointer is to stay in. A Mac has nothing that
/// holds it there, so it is put back each time this is asked for again.
pub struct Confined {
    pub to: RECT,
}

pub fn confine_pointer(rect: RECT) -> Option<Confined> {
    if rect.right <= rect.left || rect.bottom <= rect.top {
        return None;
    }
    let at = pointer()?;
    let inside = (at.x.clamp(rect.left, rect.right - 1), at.y.clamp(rect.top, rect.bottom - 1));
    if inside != (at.x, at.y) {
        move_pointer(inside.0, inside.1);
    }
    Some(Confined { to: rect })
}

/// One screen, in points.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Monitor {
    pub area: RECT,
    pub primary: bool,
    /// 0 when the Mac doesn't say.
    pub refresh_hz: u32,
}

/// The screens there are, the main one first.
pub fn monitors() -> Vec<Monitor> {
    let mut ids = [0u32; 16];
    let mut found = 0;
    // SAFETY: fills in at most as many as there is room for.
    if unsafe { CGGetActiveDisplayList(ids.len() as u32, ids.as_mut_ptr(), &mut found) } != 0 {
        return Vec::new();
    }
    let main = unsafe { CGMainDisplayID() };
    let mut all: Vec<Monitor> = ids
        .iter()
        .take(found as usize)
        .map(|&id| {
            // SAFETY: a display that has gone gives an empty area and no mode.
            let (area, rate) = unsafe {
                let mode = CGDisplayCopyDisplayMode(id);
                let rate = if mode.is_null() {
                    0.0
                } else {
                    CGDisplayModeGetRefreshRate(CFType::wrap_under_create_rule(mode).as_CFTypeRef())
                };
                (CGDisplayBounds(id), rate)
            };
            let (left, top) = (area.origin.x as i32, area.origin.y as i32);
            Monitor {
                area: RECT { left, top, right: left + area.size.width as i32, bottom: top + area.size.height as i32 },
                primary: id == main,
                refresh_hz: rate.round() as u32,
            }
        })
        .collect();
    all.sort_by_key(|monitor| !monitor.primary);
    all
}

/// The screen most of the window is on.
pub fn monitor_of(window: isize) -> Option<Monitor> {
    let rect = geometry(window)?;
    let shared = |monitor: &Monitor| {
        let across = (rect.right.min(monitor.area.right) - rect.left.max(monitor.area.left)).max(0);
        let down = (rect.bottom.min(monitor.area.bottom) - rect.top.max(monitor.area.top)).max(0);
        i64::from(across) * i64::from(down)
    };
    monitors().into_iter().max_by_key(shared)
}

/// The number of one of Omoio's own windows.
pub fn id_of(window: &impl raw_window_handle::HasWindowHandle) -> Option<isize> {
    use raw_window_handle::RawWindowHandle;
    let RawWindowHandle::AppKit(handle) = window.window_handle().ok()?.as_raw() else {
        return None;
    };
    // SAFETY: the view of a window Tauri holds, only asked for its number.
    unsafe {
        let view: *const objc2::runtime::AnyObject = handle.ns_view.as_ptr().cast();
        let window: *const objc2::runtime::AnyObject = objc2::msg_send![view, window];
        if window.is_null() {
            return None;
        }
        let number: isize = objc2::msg_send![window, windowNumber];
        (number > 0).then_some(number)
    }
}

/// Every window of a Mac may be see-through.
pub fn composited() -> bool {
    true
}

pub const OPAQUE: (u8, u8, u8) = (16, 18, 24);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_games_window_is_told_from_a_message_and_a_menu() {
        let sized = |width, height| RECT { left: 640, top: 242, right: 640 + width, bottom: 242 + height };
        // Dolphin's game window and its message, as seen on a Mac.
        assert!(fits_a_game(0, &sized(640, 508)));
        assert!(!fits_a_game(0, &sized(420, 227)));
        // A menu, and the menu bar.
        assert!(!fits_a_game(101, &sized(640, 508)));
        assert!(!fits_a_game(24, &sized(1920, 24)));
    }

    #[test]
    fn no_window_is_no_games() {
        assert!(!sized_for_a_game(0));
    }
}
