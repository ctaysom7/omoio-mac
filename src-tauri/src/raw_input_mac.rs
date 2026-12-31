//! The Mac half of raw_input.rs: the keyboard and mouse while an emulator is in
//! front.
//!
//! Which keys are held is asked of the Mac many times a second, which takes no
//! permission. The mouse's movement comes from CGGetLastMouseDelta, what it
//! moved since it was last asked. The wheel can only be heard as an event,
//! which takes the Input Monitoring permission, so it isn't read yet.

pub use crate::keys::evdev_of_scan;

use crate::keyboard_pad::Snapshot;
use crate::win_types::POINT;
use crate::x11;
use std::collections::HashSet;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

#[link(name = "CoreGraphics", kind = "framework")]
extern "C" {
    fn CGGetLastMouseDelta(across: *mut i32, down: *mut i32);
}

const EVERY: Duration = Duration::from_millis(4);

#[derive(Default)]
struct State {
    keys: HashSet<u16>,
    buttons: u8,
    dx: i32,
    dy: i32,
}

static STATE: Mutex<Option<State>> = Mutex::new(None);

fn state() -> std::sync::MutexGuard<'static, Option<State>> {
    STATE.lock().unwrap_or_else(PoisonError::into_inner)
}

/// What is held now, and how far the mouse moved since the last time.
pub fn take() -> Snapshot {
    let mut state = state();
    let Some(state) = state.as_mut() else {
        return Snapshot::default();
    };
    Snapshot {
        keys: state.keys.clone(),
        buttons: state.buttons,
        wheel_up: 0,
        wheel_down: 0,
        dx: std::mem::take(&mut state.dx),
        dy: std::mem::take(&mut state.dy),
    }
}

/// The mouse buttons held now, 0 while nothing is read.
pub fn buttons() -> u8 {
    state().as_ref().map_or(0, |state| state.buttons)
}

/// The reader's thread, to be stopped.
pub struct Reader {
    stop: Arc<AtomicBool>,
    thread: std::thread::JoinHandle<()>,
}

impl Reader {
    pub fn stop(self) {
        self.stop.store(true, Ordering::SeqCst);
        let _ = self.thread.join();
        *state() = None;
    }
}

/// Starts reading the keyboard and mouse.
pub fn start() -> Result<Reader, String> {
    *state() = Some(State::default());
    let stop = Arc::new(AtomicBool::new(false));
    let stopped = stop.clone();
    let places: Vec<(u16, u16)> = crate::core::keys::KEYS
        .iter()
        .filter_map(|&(_, scan)| Some((scan, crate::keys::mac_of_evdev(crate::keys::evdev_of_scan(scan)?)?)))
        .collect();
    let thread = std::thread::spawn(move || {
        while !stopped.load(Ordering::SeqCst) {
            let keys = places.iter().filter(|(_, key)| x11::mac_key_down(*key)).map(|(scan, _)| *scan).collect();
            // The order the rest of Omoio has them in: left, right, middle,
            // back and forward.
            let buttons = (0..5u32).filter(|&button| x11::button_down(button)).fold(0, |all, button| all | 1 << button);
            let (mut dx, mut dy) = (0, 0);
            // SAFETY: fills in the two numbers given.
            unsafe { CGGetLastMouseDelta(&mut dx, &mut dy) };
            if let Some(state) = state().as_mut() {
                state.keys = keys;
                state.buttons = buttons;
                state.dx += dx;
                state.dy += dy;
            }
            std::thread::sleep(EVERY);
        }
    });
    Ok(Reader { stop, thread })
}

/// There is no window for the pointer to rest on.
pub fn rest_at(_at: Option<POINT>) -> bool {
    false
}
