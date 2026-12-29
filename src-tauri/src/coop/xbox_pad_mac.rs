//! The friend's pad in a PS3 game. Apple lets only programs it has approved
//! make a controller that isn't there, so there is none on a Mac, and the host
//! is told so.

use super::Seating;
use crate::core::pad_layout::Pad;
use tauri::AppHandle;

const NOT_IN: &str = "A friend can't play in a PS3 game on a Mac yet.";

pub fn waiting() -> Pad {
    Pad { device: String::new(), name: String::new(), handler: String::new(), family: "generic".into() }
}

pub fn friend() -> Option<Pad> {
    None
}

pub struct XboxPad(());

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[allow(dead_code)]
pub enum Out {
    NotBack,
    Gone,
}

impl XboxPad {
    pub fn for_game(_app: &AppHandle, _title_id: &str, _seating: &Seating) -> Result<XboxPad, String> {
        Err(NOT_IN.to_string())
    }

    pub fn for_running(_seating: &Seating, _slot: usize, _pid: u32) -> Result<XboxPad, String> {
        Err(NOT_IN.to_string())
    }

    pub fn would_land_in(_slot: usize) -> bool {
        false
    }

    pub fn out(&self) -> Option<Out> {
        None
    }
}
