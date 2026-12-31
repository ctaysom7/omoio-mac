//! The Mac half of qt.rs. The windows go through x11_mac.rs. The widgets in
//! them are not read yet: the Accessibility API gives them, as UI Automation
//! does on Windows and AT-SPI on Linux, but how Qt names each there has to be
//! seen on a Mac first. Until then `Automation::new` gives none, so a portal
//! worked through an emulator's windows says it can't be reached, and only the
//! emulators with a portal server of their own (portal_ipc.rs) have the menu.

#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, dead_code)]

use super::{soon, WAIT};
use crate::keys::{self, VIRTUAL_KEY};
use crate::win_types::HWND;
use crate::x11;
use std::time::Duration;

/// AT-SPI's numbers for the roles used here (`AtspiRole`, atspi-constants.h).
pub mod role {
    pub const ALERT: u32 = 2;
    pub const CHECK_BOX: u32 = 7;
    pub const CHECK_MENU_ITEM: u32 = 8;
    pub const COMBO_BOX: u32 = 11;
    pub const DIALOG: u32 = 16;
    pub const FILE_CHOOSER: u32 = 19;
    pub const FILLER: u32 = 20;
    pub const FRAME: u32 = 23;
    pub const LABEL: u32 = 29;
    pub const LIST: u32 = 31;
    pub const LIST_ITEM: u32 = 32;
    pub const MENU: u32 = 33;
    pub const MENU_BAR: u32 = 34;
    pub const MENU_ITEM: u32 = 35;
    pub const PANEL: u32 = 39;
    pub const PASSWORD_TEXT: u32 = 40;
    pub const PROGRESS_BAR: u32 = 42;
    pub const PUSH_BUTTON: u32 = 43;
    pub const RADIO_BUTTON: u32 = 44;
    pub const RADIO_MENU_ITEM: u32 = 45;
    pub const SCROLL_PANE: u32 = 49;
    pub const TABLE: u32 = 55;
    pub const TABLE_CELL: u32 = 56;
    pub const TEXT: u32 = 61;
    pub const TOGGLE_BUTTON: u32 = 62;
    pub const TREE: u32 = 65;
    pub const TREE_TABLE: u32 = 66;
    pub const ENTRY: u32 = 79;
    pub const GROUPING: u32 = 99;
    pub const STATIC: u32 = 116;
}


/// Nothing to turn on: a Mac's programs answer once the player allows Omoio to
/// ask them.
pub fn turn_on_accessibility() {}

#[derive(Clone, Copy)]
enum Never {}

/// A widget. There is none, so nothing asked of one is ever answered.
#[derive(Clone)]
pub struct IUIAutomationElement(Never);

impl IUIAutomationElement {
    pub fn children(&self) -> Vec<IUIAutomationElement> {
        match self.0 {}
    }
    pub fn role(&self) -> u32 {
        match self.0 {}
    }
    pub fn percent(&self) -> u32 {
        match self.0 {}
    }
    pub fn extents(&self) -> Option<(i32, i32, i32, i32)> {
        match self.0 {}
    }
    pub fn is_showing(&self) -> bool {
        match self.0 {}
    }
    pub fn run(&self, _action: &str) -> Option<()> {
        match self.0 {}
    }
    /// # Safety
    /// Nothing to uphold: unsafe only as Windows' is, which shared code calls.
    pub unsafe fn SetFocus(&self) -> Result<(), ()> {
        match self.0 {}
    }
    /// # Safety
    /// Nothing to uphold: unsafe only as Windows' is, which shared code calls.
    pub unsafe fn CurrentAutomationId(&self) -> Result<String, ()> {
        match self.0 {}
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UIA_CONTROLTYPE_ID(pub i32);

pub const UIA_ButtonControlTypeId: UIA_CONTROLTYPE_ID = UIA_CONTROLTYPE_ID(50000);
pub const UIA_CheckBoxControlTypeId: UIA_CONTROLTYPE_ID = UIA_CONTROLTYPE_ID(50002);
pub const UIA_ListItemControlTypeId: UIA_CONTROLTYPE_ID = UIA_CONTROLTYPE_ID(50007);
pub const UIA_ListControlTypeId: UIA_CONTROLTYPE_ID = UIA_CONTROLTYPE_ID(50008);
pub const UIA_ComboBoxControlTypeId: UIA_CONTROLTYPE_ID = UIA_CONTROLTYPE_ID(50003);
pub const UIA_EditControlTypeId: UIA_CONTROLTYPE_ID = UIA_CONTROLTYPE_ID(50004);
pub const UIA_MenuItemControlTypeId: UIA_CONTROLTYPE_ID = UIA_CONTROLTYPE_ID(50011);
pub const UIA_RadioButtonControlTypeId: UIA_CONTROLTYPE_ID = UIA_CONTROLTYPE_ID(50013);
pub const UIA_TextControlTypeId: UIA_CONTROLTYPE_ID = UIA_CONTROLTYPE_ID(50020);
pub const UIA_CustomControlTypeId: UIA_CONTROLTYPE_ID = UIA_CONTROLTYPE_ID(50025);
pub const UIA_GroupControlTypeId: UIA_CONTROLTYPE_ID = UIA_CONTROLTYPE_ID(50026);

pub struct Automation(Never);

impl Automation {
    pub fn new() -> Option<Self> {
        None
    }
    pub fn window(&self, _window: HWND) -> Option<IUIAutomationElement> {
        match self.0 {}
    }
    pub fn toplevels(&self, _pid: u32) -> Vec<IUIAutomationElement> {
        match self.0 {}
    }
    pub fn all(&self, _within: &IUIAutomationElement, _id: &str) -> Vec<IUIAutomationElement> {
        match self.0 {}
    }
    pub fn of_kind(&self, _within: &IUIAutomationElement, _kind: UIA_CONTROLTYPE_ID) -> Vec<IUIAutomationElement> {
        match self.0 {}
    }
    pub fn of_role(&self, _within: &IUIAutomationElement, _wanted: u32) -> Vec<IUIAutomationElement> {
        match self.0 {}
    }
    pub fn first(&self, _within: &IUIAutomationElement, _id: &str) -> Option<IUIAutomationElement> {
        match self.0 {}
    }
    pub fn child(
        &self,
        _within: &IUIAutomationElement,
        _kind: UIA_CONTROLTYPE_ID,
        _label: Option<&str>,
    ) -> Option<IUIAutomationElement> {
        match self.0 {}
    }
    pub fn child_names(&self, _within: &IUIAutomationElement, _kind: UIA_CONTROLTYPE_ID) -> Vec<String> {
        match self.0 {}
    }
    pub fn menu_item(&self, _within: &IUIAutomationElement, _label: &str) -> Option<IUIAutomationElement> {
        match self.0 {}
    }
}

pub fn enabled(element: &IUIAutomationElement) -> bool {
    match element.0 {}
}
pub fn name(element: &IUIAutomationElement) -> String {
    match element.0 {}
}
pub fn value(element: &IUIAutomationElement) -> String {
    match element.0 {}
}
pub fn set_value(element: &IUIAutomationElement, _text: &str) -> Option<()> {
    match element.0 {}
}
pub fn invoke(element: &IUIAutomationElement) -> Option<()> {
    match element.0 {}
}
pub fn expand(element: &IUIAutomationElement) -> Option<()> {
    match element.0 {}
}
pub fn is_selected(element: &IUIAutomationElement) -> bool {
    match element.0 {}
}
pub fn picked(list: &IUIAutomationElement) -> String {
    match list.0 {}
}
pub fn press(button: &IUIAutomationElement, _window: HWND) -> Option<()> {
    match button.0 {}
}

pub fn key(window: HWND, key: VIRTUAL_KEY) {
    if let Some(keysym) = keys::keysym(key) {
        x11::send_key(window.id(), keysym);
    }
}

/// Sends the key and says whether it went. A Mac doesn't say if it was taken.
pub fn key_taken(window: HWND, key: VIRTUAL_KEY, _limit: Duration) -> bool {
    keys::keysym(key).is_some_and(|keysym| x11::send_key(window.id(), keysym))
}

pub fn all_windows(pid: u32) -> Vec<HWND> {
    x11::windows_of(pid).into_iter().map(HWND::of).collect()
}

pub fn showing(pid: u32) -> Vec<HWND> {
    all_windows(pid).into_iter().filter(|&window| visible(window)).collect()
}

pub fn visible(window: HWND) -> bool {
    x11::visible(window.id())
}

pub fn title(window: HWND) -> String {
    x11::title(window.id())
}

/// The window's class. A menu or a combo box's list says "Popup" after it, as
/// Qt's window classes on Windows do, which shared code looks for.
pub fn class(window: HWND) -> String {
    let class = x11::class(window.id());
    if x11::kind(window.id()) == x11::Kind::Popup {
        format!("{class} Popup")
    } else {
        class
    }
}

/// Out of sight, where it still works: without a frame or a place in the
/// taskbar, unseen and behind the others, and off the screen as far as the
/// window manager lets it go.
pub fn out_of_sight(window: HWND) {
    let id = window.id();
    x11::set_unseen(id, true);
    x11::set_decorated(id, false);
    x11::set_skip_taskbar(id, true);
    if let Some(at) = x11::geometry(id) {
        x11::move_resize(id, -32000, -32000, at.right - at.left, at.bottom - at.top);
    }
}

pub fn out_of_the_switcher(window: HWND) {
    x11::set_skip_taskbar(window.id(), true);
}

pub fn hide(window: HWND) {
    x11::hide(window.id());
}

pub fn gone(window: HWND) -> bool {
    soon(WAIT, || (!visible(window)).then_some(())).is_some()
}

pub fn arrives(pid: u32, wanted: &str) -> Option<HWND> {
    soon(WAIT, || {
        let window = showing(pid).into_iter().find(|&w| title(w) == wanted)?;
        out_of_sight(window);
        Some(window)
    })
}

pub fn arrives_over(pid: u32, wanted: &str, owner: HWND) -> Option<HWND> {
    soon(WAIT, || {
        let window = showing(pid)
            .into_iter()
            .find(|&w| title(w) == wanted && x11::owner(w.id()) == Some(owner.id()))?;
        out_of_sight(window);
        Some(window)
    })
}

pub fn open_menus(pid: u32) -> Vec<HWND> {
    showing(pid).into_iter().filter(|&window| x11::kind(window.id()) == x11::Kind::Popup).collect()
}

pub fn process_of(window: HWND) -> u32 {
    x11::pid_of(window.id())
}

pub fn owned_by(pid: u32, window: HWND) -> bool {
    x11::owner(window.id()).is_some_and(|owner| x11::pid_of(owner) == pid)
}
