//! The Mac half of capture.rs. Not written yet: ScreenCaptureKit is what it
//! takes. Until then every capture is turned down, and the host is told that
//! the friend can't be shown the game.

use super::Wake;
use crate::coop::encode::{Nv12, Shape};
use std::sync::mpsc::Sender;

pub(super) type Made<T> = Result<T, String>;

pub(super) fn failed(step: &'static str) -> impl FnOnce(String) -> String {
    move |why| {
        crate::omoio_log::line(&format!("a friend's picture: {step} failed: {why}"));
        why
    }
}

pub(in crate::coop) fn go_first() {}

pub(super) fn belongs(window: isize, pid: u32) -> bool {
    let owner = crate::x11::pid_of(window);
    owner != 0 && owner == pid
}

pub(super) fn away(window: isize) -> bool {
    !crate::x11::visible(window)
}

pub(super) struct Shot {
    pub(super) at_us: u64,
}

pub(super) struct Grab(());

impl Grab {
    pub(super) fn start(_window: isize, _wake: Sender<Wake>) -> Made<Grab> {
        Err(failed("capturing a window")("not made for the Mac yet".into()))
    }

    pub(super) fn newest(&mut self) -> Made<Option<Shot>> {
        Ok(None)
    }

    pub(super) fn read(&mut self, _shot: &Shot, _shape: Shape) -> Made<Nv12> {
        Err("not made for the Mac yet".into())
    }
}
