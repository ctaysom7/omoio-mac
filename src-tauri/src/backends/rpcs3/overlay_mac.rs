//! The Mac half of overlay.rs. A Mac lets no program take another's window
//! into its own, so the game keeps the emulator's window, beside Omoio's or
//! over the whole screen.

use crate::x11;

/// Whether a window is the game's. Its title says so, and reading that takes a
/// permission the player may not have given. Until then a window big enough
/// for a game is taken for it: with none ever found, every game counted as one
/// that never opened, and was ended a few seconds into its start whenever its
/// emulator's log paused there (a playtest on a Mac, 31 December 2026).
fn is_the_games(window: isize, is_game: &dyn Fn(&str) -> bool) -> bool {
    if x11::trusted() {
        is_game(&x11::title(window))
    } else {
        x11::sized_for_a_game(window)
    }
}

pub fn find_window(pid: u32, is_game: &dyn Fn(&str) -> bool) -> Option<isize> {
    x11::windows_of(pid).into_iter().find(|&window| is_the_games(window, is_game) && x11::visible(window))
}

pub fn has_game_window(pid: u32, is_game: &dyn Fn(&str) -> bool) -> bool {
    let windows: Vec<(bool, bool)> =
        x11::windows_of(pid).into_iter().map(|window| (is_the_games(window, is_game), x11::visible(window))).collect();
    super::game_among(&windows)
}

/// Nothing to do: the window stays the emulator's.
pub fn attach(_game: isize, _host: isize) {}

pub fn exists(game: isize) -> bool {
    x11::exists(game)
}

pub fn put_behind(_window: isize, front: isize) {
    x11::activate(front);
}

pub fn can_be_covered(front: isize, game: Option<isize>) -> bool {
    let screen = |window: isize| x11::monitor_of(window).map(|monitor| monitor.area);
    let same_screen = game.is_none_or(|game| screen(game) == screen(front));
    x11::kind(front) != x11::Kind::Desktop && super::covered(x11::is_above(front), &x11::class(front), same_screen)
}

pub fn ours_has_focus(game: isize, host: isize) -> bool {
    let front = x11::active_window();
    front != 0 && (front == game || front == host)
}

pub fn hide(game: isize) {
    x11::hide(game);
}

pub fn show(game: isize) {
    x11::show(game);
}

pub fn bring_to_front(window: isize, from: isize) -> bool {
    x11::request_activation(window, from)
}

pub fn front() -> isize {
    x11::active_window()
}

pub fn process_of(window: isize) -> u32 {
    x11::pid_of(window)
}

pub fn has_owner(window: isize) -> bool {
    x11::owner(window).is_some()
}

/// Whether nothing of the window's own program stands over it and has to be
/// answered first.
pub fn enabled(window: isize) -> bool {
    !x11::windows_of(x11::pid_of(window)).into_iter().any(|other| other != window && x11::is_modal(other))
}

pub fn off_screen(window: isize) -> bool {
    x11::is_unseen(window)
}

pub fn front_belongs_to(processes: &[u32]) -> bool {
    let front = x11::active_window();
    front != 0 && processes.contains(&x11::pid_of(front))
}

/// What was last asked of the game's window, so that the player's own change
/// to it is left alone.
#[derive(Default)]
pub struct Placement {
    fullscreen: Option<bool>,
}

impl Placement {
    pub fn place(&mut self, game: isize, _host: isize, below_bar: Option<(i32, i32, i32, i32)>, _big_picture: bool) {
        let fullscreen = below_bar.is_none();
        let had = self.fullscreen.replace(fullscreen);
        // A window that starts out as one is right as it is.
        if had != Some(fullscreen) && (fullscreen || had.is_some()) && x11::is_fullscreen(game) != fullscreen {
            x11::set_fullscreen(game, fullscreen);
        }
    }
}
