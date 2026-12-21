//! App assembly (ARCHITECTURE §6): the spec, the root view, polling and global keys.

use crate::actions;
use crate::components::toast;
use crate::scenes;
use crate::screens::pane::Pane;
use crate::screens::{cast, dialogs, hexagram, library, reading, shell};
use crate::state::{Route, Ui};
use crate::store::{self, Store};
use crate::theme::Theme;
use iching::CastMethod;
use rune::{App, AppSpec, Cx, El, Key, KeyEvent, Tx};

pub fn spec() -> AppSpec<Ui> {
    AppSpec {
        min_size: Some((880.0, 600.0)),
        scenes: scenes::SCENES,
        poll: Some(actions::poll),
        on_key: Some(on_key),
        ..AppSpec::new("Ching-er", (1120.0, 780.0), Ui::default, view)
    }
}

/// The app on the in-memory store: tests and anything that must not touch the disk.
pub fn build() -> App<Ui> {
    build_with(Store::Memory)
}

/// The app on `store`. A disk store loads its history once the window is ready.
pub fn build_with(store: Store) -> App<Ui> {
    let app = App::new(spec()).chrome(rune::Chrome {
        traffic_lights: Some((14.0, 14.0)),
        ..rune::Chrome::DEFAULT
    });
    let handle = app.handle();
    let ready = handle.clone();
    let loading = store.clone();
    app.on_key_capture(capture)
        .init(move || Ui::with_store(store, Some(handle)))
        .on_ready(move |_| store::begin_load(&ready, &loading))
}

pub fn view(ui: &Ui, cx: &mut Cx<Ui>) -> El {
    ui.reduced_motion.set(cx.is_reduced_motion());
    let th = Theme::new(cx.system_dark(), &ui.settings).with_reduced_motion(cx.is_reduced_motion());
    let mut layer = Vec::new();
    let pane = match &ui.route {
        Route::Cast => cast::pane(ui, cx, &th, &mut layer),
        Route::Reading(id) => reading::pane(ui, &th, id, &mut layer),
        Route::Library => library::pane(ui, cx, &th),
        Route::Hexagram(n) => hexagram::pane(ui, &th, *n),
        Route::Components => Pane::new("components", "Components", scenes::components(&th)),
    };
    let body = shell::window(ui, cx, &th, pane);
    dialogs::mount(ui, &th, &mut layer);
    layer.extend(toast::region(ui, &th));
    rune_kit::root(body, layer)
}

/// Global shortcuts that are not menu items (menus arrive in M7).
fn on_key(ui: &mut Ui, e: &KeyEvent, tx: &mut Tx) -> bool {
    if ui.route != Route::Cast {
        return false;
    }
    match &e.key {
        Key::Command('t') | Key::Command('T') if e.mods.shift => actions::toss_all(ui, tx),
        Key::Command('t') | Key::Command('T') => actions::toss(ui, tx),
        Key::Enter if e.mods.cmd => actions::toss(ui, tx),
        Key::Text(t) if !tx.text_focused() && !e.mods.cmd => match t.as_str() {
            " " => actions::toss(ui, tx),
            "6" | "7" | "8" | "9" if ui.cast.method() == CastMethod::Manual => {
                actions::add_value(ui, tx, t.parse().unwrap_or(0));
            }
            _ => return false,
        },
        _ => return false,
    }
    true
}

/// Window-wide chords, heard before the focused control (a focused button or text field would
/// otherwise take ⌘C for itself).
fn capture(ui: &mut Ui, e: &KeyEvent, tx: &mut Tx) -> bool {
    if ui.dialog.is_some() {
        return false;
    }
    nav_key(ui, e, tx) || matches!(ui.route, Route::Reading(_)) && reading_key(ui, e, tx)
}

/// Navigation: ⌘N new reading, ⌘L library, ⌘F search, ⌘, settings, and ← / → between
/// hexagram pages (not while a text field has focus).
fn nav_key(ui: &mut Ui, e: &KeyEvent, tx: &mut Tx) -> bool {
    let plain = !e.mods.shift && !e.mods.alt;
    if is_chord(e, 'n') && plain {
        actions::new_reading(ui);
    } else if is_chord(e, 'l') && plain {
        actions::open_library(ui);
    } else if is_chord(e, 'f') && plain {
        actions::focus_search(tx);
    } else if is_chord(e, ',') && plain {
        actions::open_settings(ui);
    } else if matches!(ui.route, Route::Hexagram(_))
        && !tx.text_focused()
        && !e.mods.cmd
        && !e.mods.alt
        && !e.mods.shift
    {
        match e.key {
            Key::Left => actions::step_hexagram(ui, -1),
            Key::Right => actions::step_hexagram(ui, 1),
            _ => return false,
        }
    } else {
        return false;
    }
    true
}

/// Is this ⌘ + `c` (any shift/alt state is checked by the caller)?
fn is_chord(e: &KeyEvent, c: char) -> bool {
    e.mods.cmd && matches!(e.key, Key::Command(k) if k.eq_ignore_ascii_case(&c))
}

/// Reading shortcuts: ⇧⌘C copy for chat, ⌥⌘C copy question, ⌘E export.
fn reading_key(ui: &mut Ui, e: &KeyEvent, tx: &mut Tx) -> bool {
    if ui.dialog.is_some() {
        return false;
    }
    if is_chord(e, 'c') && e.mods.shift {
        actions::copy_for_chat(ui, tx);
    } else if is_chord(e, 'c') && e.mods.alt {
        actions::copy_question(ui, tx);
    } else if is_chord(e, 'e') && !e.mods.shift && !e.mods.alt {
        actions::export_reading(ui, tx);
    } else {
        return false;
    }
    true
}
