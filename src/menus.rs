//! Native menus (SPEC §8): the app menu items, a Reading menu and a View menu. Items are
//! disabled per route; the view re-sends the set whenever [`MenuCtx`] changes (`sync`).

use crate::actions;
use crate::state::{Route, Ui};
use rune::{MenuItem, Shortcut, Tx};

/// What decides which items are enabled. `Copy` so the view can compare it every frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MenuCtx {
    pub route: RouteKind,
    /// A dialog is open: every item waits.
    pub modal: bool,
    pub can_toss: bool,
    pub has_question: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RouteKind {
    Cast,
    Reading,
    Library,
    Hexagram,
}

pub fn ctx(ui: &Ui) -> MenuCtx {
    let (route, has_question) = match &ui.route {
        Route::Cast => (RouteKind::Cast, false),
        Route::Reading(_) => (
            RouteKind::Reading,
            actions::current(ui).is_some_and(|r| !r.question.trim().is_empty()),
        ),
        Route::Library => (RouteKind::Library, false),
        Route::Hexagram(_) => (RouteKind::Hexagram, false),
    };
    MenuCtx {
        route,
        modal: ui.dialog.is_some(),
        can_toss: ui.cast.can_toss(),
        has_question,
    }
}

fn sc(s: &str) -> Shortcut {
    s.parse().expect("valid shortcut")
}

type Act = fn(&mut Ui, &mut Tx);

fn item(title: &str, id: &str, keys: &str, on: bool, act: Act, menu: Option<&str>) -> MenuItem<Ui> {
    let mut m = MenuItem::new(title, act).id(id).enabled(on);
    if !keys.is_empty() {
        m = m.key_equivalent(sc(keys));
    }
    match menu {
        Some(name) => m.menu(name),
        None => m,
    }
}

fn copy_chat(ui: &mut Ui, tx: &mut Tx) {
    match ui.route {
        Route::Hexagram(_) => actions::copy_hexagram(ui, tx),
        _ => actions::copy_for_chat(ui, tx),
    }
}

/// Every custom item, with `enabled` set for `c`. Ids are stable; tests find items by id.
pub fn items(c: MenuCtx) -> Vec<MenuItem<Ui>> {
    let free = !c.modal;
    let cast = free && c.route == RouteKind::Cast && c.can_toss;
    let reading = free && c.route == RouteKind::Reading;
    let hexagram = free && c.route == RouteKind::Hexagram;
    let r = Some("Reading");
    let v = Some("View");
    vec![
        MenuItem::about("About Ching-er", |ui: &mut Ui, _| actions::open_about(ui))
            .id("about")
            .enabled(free),
        MenuItem::separator(),
        item(
            "Settings\u{2026}",
            "settings",
            "mod+comma",
            free,
            |ui, _| actions::open_settings(ui),
            None,
        ),
        item(
            "New Reading",
            "new-reading",
            "mod+n",
            free,
            |ui, _| actions::new_reading(ui),
            r,
        ),
        item("Toss Coins", "toss", "mod+t", cast, actions::toss, r),
        item(
            "Toss All",
            "toss-all",
            "mod+shift+t",
            cast,
            actions::toss_all,
            r,
        ),
        MenuItem::separator().menu("Reading"),
        item(
            "Copy Reading",
            "copy-chat",
            "mod+shift+c",
            reading || hexagram,
            copy_chat,
            r,
        ),
        item(
            "Copy Question",
            "copy-question",
            "mod+alt+c",
            reading && c.has_question,
            actions::copy_question,
            r,
        ),
        item(
            "Export as PDF\u{2026}",
            "export-pdf",
            "mod+e",
            reading,
            actions::export_pdf,
            r,
        ),
        item(
            "Export as Markdown\u{2026}",
            "export-markdown",
            "mod+shift+e",
            reading,
            actions::export_markdown,
            r,
        ),
        item(
            "Delete Reading\u{2026}",
            "delete",
            "mod+backspace",
            reading,
            |ui, _| actions::request_delete(ui),
            r,
        )
        .keys_first(),
        item(
            "Library",
            "library",
            "mod+l",
            free,
            |ui, _| actions::open_library(ui),
            v,
        ),
        item(
            "Search",
            "search",
            "mod+f",
            free,
            |_, tx| actions::focus_search(tx),
            v,
        ),
        MenuItem::separator().menu("View"),
        item(
            "Previous Hexagram",
            "prev-hexagram",
            "mod+bracketleft",
            hexagram,
            |ui, _| actions::step_hexagram(ui, -1),
            v,
        ),
        item(
            "Next Hexagram",
            "next-hexagram",
            "mod+bracketright",
            hexagram,
            |ui, _| actions::step_hexagram(ui, 1),
            v,
        ),
    ]
}

/// Re-sends the menu set when what decides it has changed since the last send. Called from the
/// root view each commit; a no-op (one compare) otherwise, and in tests without an app handle.
pub fn sync(ui: &Ui) {
    let c = ctx(ui);
    if ui.menu_sent.get() == Some(c) {
        return;
    }
    ui.menu_sent.set(Some(c));
    if let Some(handle) = &ui.handle {
        let _ = handle.set_menu(items(c));
    }
}
