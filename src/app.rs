//! App assembly (ARCHITECTURE §6): the spec, the root view, polling and global keys.

use crate::actions;
use crate::scenes;
use crate::screens::{cast, reading, sidebar};
use crate::state::{Route, Ui};
use crate::theme::Theme;
use iching::CastMethod;
use rune::{Anim, App, AppSpec, Cx, El, Key, KeyEvent, Tx, row};

pub fn spec() -> AppSpec<Ui> {
    AppSpec {
        min_size: Some((880.0, 600.0)),
        scenes: scenes::SCENES,
        poll: Some(actions::poll),
        on_key: Some(on_key),
        ..AppSpec::new("Ching-er", (1120.0, 780.0), Ui::default, view)
    }
}

pub fn build() -> App<Ui> {
    App::new(spec()).chrome(rune::Chrome {
        traffic_lights: Some((14.0, 14.0)),
        ..rune::Chrome::DEFAULT
    })
}

pub fn view(ui: &Ui, cx: &mut Cx<Ui>) -> El {
    ui.reduced_motion.set(cx.is_reduced_motion());
    let th = Theme::new(cx.system_dark(), &ui.settings).with_reduced_motion(cx.is_reduced_motion());
    let mut layer = Vec::new();
    let content = match &ui.route {
        Route::Cast => cast::view(ui, cx, &th, &mut layer),
        Route::Reading(id) => reading::view(ui, &th, id),
        Route::Components => scenes::components(&th),
    };
    let body = row()
        .w_full()
        .h_full()
        .fill(th.c.page)
        .hover_motion_within(Anim::INSTANT, Anim::INSTANT)
        .child(sidebar::sidebar(&th))
        .child(content);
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
