//! Navigation between screens: library, hexagram pages, back, and the sidebar's shortcuts.

use super::{commit_notes, show_toast};
use crate::copy;
use crate::state::{Dialog, LibraryMode, Route, ToastKind, Ui};
use iching::export;
use rune::Tx;

/// The sidebar's search field (⌘F).
pub const SEARCH_SCOPE: &str = "sidebar/search";

/// "Library": the grid or the matrix.
pub fn open_library(ui: &mut Ui) {
    commit_notes(ui);
    ui.route = Route::Library;
}

/// Opens hexagram `n`'s page. Its back button returns to a library or a reading, whichever it
/// was opened from; moving between hexagram pages keeps that.
pub fn open_hexagram(ui: &mut Ui, n: u8) {
    if !(1..=64).contains(&n) {
        return;
    }
    commit_notes(ui);
    if !matches!(ui.route, Route::Hexagram(_)) {
        ui.back = Some(ui.route.clone());
    }
    ui.route = Route::Hexagram(n);
}

/// The previous (`-1`) or next (`+1`) hexagram, wrapping 64 to 1.
pub fn step_hexagram(ui: &mut Ui, delta: i8) {
    if let Route::Hexagram(n) = ui.route {
        ui.route = Route::Hexagram(wrap_hexagram(n, delta));
    }
}

/// `n` moved by `delta` around 1..=64.
pub fn wrap_hexagram(n: u8, delta: i8) -> u8 {
    ((n as i16 - 1 + delta as i16).rem_euclid(64) + 1) as u8
}

/// Where the back button of a hexagram page goes, if it still exists.
pub fn back_target(ui: &Ui) -> Route {
    match &ui.back {
        Some(Route::Reading(id)) if ui.history.find(id).is_some() => Route::Reading(id.clone()),
        _ => Route::Library,
    }
}

/// The back button: to the library or reading the page was opened from.
pub fn go_back(ui: &mut Ui) {
    let target = back_target(ui);
    ui.back = None;
    match target {
        Route::Reading(id) => super::open_reading(ui, &id),
        other => ui.route = other,
    }
}

/// "Copy for chat" on a hexagram page (DOMAIN §7.1, the hexagram section).
pub fn copy_hexagram(ui: &mut Ui, tx: &mut Tx) {
    if let Route::Hexagram(n) = ui.route {
        let text = export::hexagram_chat(ui.lib, n);
        tx.copy(text.clone());
        ui.last_copied = Some(text);
        show_toast(ui, tx, ToastKind::Info, copy::TOAST_COPIED);
    }
}

pub fn set_library_mode(ui: &mut Ui, mode: LibraryMode) {
    ui.library_mode = mode;
}

/// ⌘F: into the sidebar's search field.
pub fn focus_search(tx: &mut Tx) {
    tx.focus_in(SEARCH_SCOPE, "input", true);
}

/// The settings gear. A placeholder dialog until M7.
pub fn open_settings(ui: &mut Ui) {
    ui.dialog = Some(Dialog::Settings);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hexagram_numbers_wrap() {
        assert_eq!(wrap_hexagram(64, 1), 1);
        assert_eq!(wrap_hexagram(1, -1), 64);
        assert_eq!(wrap_hexagram(3, 1), 4);
        assert_eq!(wrap_hexagram(3, -1), 2);
    }
}
