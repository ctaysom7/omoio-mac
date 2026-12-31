//! The text on the Mac's clipboard.

use objc2_app_kit::{NSPasteboard, NSPasteboardTypeString};

pub fn text() -> Option<String> {
    // SAFETY: a name AppKit gives, which is there as long as it is loaded.
    let words = unsafe { NSPasteboardTypeString };
    NSPasteboard::generalPasteboard().stringForType(words).map(|text| text.to_string()).filter(|text| !text.is_empty())
}
