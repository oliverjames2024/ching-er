//! App assembly (ARCHITECTURE §6): the spec, the root view, polling and global keys.

use crate::actions;
use crate::components::toast;
use crate::menus;
use crate::scenes;
use crate::screens::{cast, dialogs, hexagram, library, reading, shell};
use crate::state::{Route, Ui};
use crate::store::{self, Store};
use crate::theme::{Theme, metrics};
use iching::CastMethod;
use rune::{App, AppSpec, Cx, El, Key, KeyEvent, Tx};

fn spec(root: fn(&Ui, &mut Cx<Ui>) -> El) -> AppSpec<Ui> {
    AppSpec {
        min_size: Some((880.0, 600.0)),
        scenes: scenes::SCENES,
        poll: Some(actions::poll),
        on_key: Some(on_key),
        ..AppSpec::new("Ching-er", (1120.0, 780.0), Ui::default, root)
    }
}

/// The app on the in-memory store: tests and anything that must not touch the disk.
#[cfg(test)]
pub fn build() -> App<Ui> {
    build_with(Store::Memory)
}

/// The app on `store`. A disk store loads its history once the window is ready.
pub fn build_with(store: Store) -> App<Ui> {
    assemble(store, view)
}

/// The in-memory app under a different root view (tests that force Reduce Motion).
#[cfg(test)]
pub fn build_with_view(root: fn(&Ui, &mut Cx<Ui>) -> El) -> App<Ui> {
    assemble(Store::Memory, root)
}

fn assemble(store: Store, root: fn(&Ui, &mut Cx<Ui>) -> El) -> App<Ui> {
    // The integrated titlebar (DESIGN §7) on every OS: macOS keeps its traffic lights, Windows
    // gets Rune's caption buttons at the trailing edge, and Linux gets Rune's own frame (round
    // buttons from the desktop's layout). `Cx::chrome_insets` says what the controls take.
    let app = App::new(spec(root)).titlebar(
        rune::Titlebar::new(metrics::TITLEBAR_H)
            .traffic_lights(14.0, 14.0)
            .own_frame(true),
    );
    let handle = app.handle();
    let ready = handle.clone();
    let loading = store.clone();
    let app = menus::items(menus::ctx(&Ui::default()))
        .into_iter()
        .fold(app.standard_menus(), App::menu_item);
    app.on_key_capture(capture)
        .init(move || Ui::with_store(store, Some(handle)))
        .on_ready(move |_| store::begin_load(&ready, &loading))
}

pub fn view(ui: &Ui, cx: &mut Cx<Ui>) -> El {
    ui.reduced_motion.set(cx.is_reduced_motion());
    menus::sync(ui);
    let dark = actions::is_dark(ui.settings.appearance, cx.system_dark());
    let th = Theme::new(dark, &ui.settings).with_reduced_motion(cx.is_reduced_motion());
    let mut layer = Vec::new();
    let pane = match &ui.route {
        Route::Cast => cast::pane(ui, cx, &th, &mut layer),
        Route::Reading(id) => reading::pane(ui, &th, id, &mut layer),
        Route::Library => library::pane(ui, cx, &th),
        Route::Hexagram(n) => hexagram::pane(ui, &th, *n),
    };
    let body = shell::window(ui, cx, &th, pane);
    dialogs::mount(ui, &th, &mut layer);
    layer.extend(toast::region(ui, &th));
    rune_kit::root(body, layer)
}

/// Keys that are not menu items: Space, 6 to 9 and ⌘↩ on the cast screen. Everything with a menu
/// item (⌘T, ⇧⌘T, ...) arrives through the menu, never here, so nothing fires twice.
fn on_key(ui: &mut Ui, e: &KeyEvent, tx: &mut Tx) -> bool {
    if ui.route != Route::Cast {
        return false;
    }
    match &e.key {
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

/// ← / → between hexagram pages, heard before the focused control (not while typing).
fn capture(ui: &mut Ui, e: &KeyEvent, tx: &mut Tx) -> bool {
    let plain = !e.mods.cmd && !e.mods.alt && !e.mods.shift;
    if ui.dialog.is_some() || !plain || tx.text_focused() || !matches!(ui.route, Route::Hexagram(_))
    {
        return false;
    }
    match e.key {
        Key::Left => actions::step_hexagram(ui, -1),
        Key::Right => actions::step_hexagram(ui, 1),
        _ => return false,
    }
    true
}
