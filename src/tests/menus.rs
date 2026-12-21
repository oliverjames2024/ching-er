//! SPEC §8: the menu items, their shortcuts, their per-route enabled state, and TESTING §2 test 13
//! (keyboard shortcuts). Headless runs have no native menu bar, so items are picked through
//! `menu(..)`; Space, 6 to 9 and the arrows go through real key events.

use super::*;
use crate::menus::{self, MenuCtx, RouteKind};
use crate::scenes::{history, reading as scene};
use crate::state::{Dialog, Route};

fn ctx(route: RouteKind) -> MenuCtx {
    MenuCtx {
        route,
        modal: false,
        can_toss: true,
        has_question: true,
    }
}

fn enabled(c: MenuCtx) -> Vec<(String, bool)> {
    menus::items(c)
        .iter()
        .filter(|i| !i.is_separator())
        .map(|i| (i.item_id().to_string(), i.is_enabled()))
        .collect()
}

fn on(list: &[(String, bool)], id: &str) -> bool {
    list.iter().find(|(i, _)| i == id).expect(id).1
}

#[test]
fn every_item_and_shortcut_of_spec_8_exists() {
    let items = menus::items(ctx(RouteKind::Cast));
    let find = |id: &str| items.iter().find(|i| i.item_id() == id).expect(id);
    let table = [
        ("settings", "Settings\u{2026}", "mod+comma"),
        ("new-reading", "New Reading", "mod+n"),
        ("toss", "Toss Coins", "mod+t"),
        ("toss-all", "Toss All", "mod+shift+t"),
        ("copy-chat", "Copy Reading", "mod+shift+c"),
        ("copy-question", "Copy Question", "mod+alt+c"),
        ("export-pdf", "Export as PDF\u{2026}", "mod+e"),
        (
            "export-markdown",
            "Export as Markdown\u{2026}",
            "mod+shift+e",
        ),
        ("delete", "Delete Reading\u{2026}", "mod+backspace"),
        ("library", "Library", "mod+l"),
        ("search", "Search", "mod+f"),
        ("prev-hexagram", "Previous Hexagram", "mod+bracketleft"),
        ("next-hexagram", "Next Hexagram", "mod+bracketright"),
    ];
    for (id, title, keys) in table {
        let item = find(id);
        assert_eq!(item.title(), title, "{id}");
        assert_eq!(
            item.key_equivalent_shortcut(),
            Some(&keys.parse().unwrap()),
            "{id}"
        );
    }
    assert!(find("about").is_about());
    let reading_menu = [
        "new-reading",
        "toss",
        "toss-all",
        "copy-chat",
        "copy-question",
        "export-pdf",
        "export-markdown",
        "delete",
    ];
    for id in reading_menu {
        assert_eq!(
            find(id).location(),
            &rune::MenuLocation::Named("Reading".into())
        );
    }
    for id in ["library", "search", "prev-hexagram", "next-hexagram"] {
        assert_eq!(
            find(id).location(),
            &rune::MenuLocation::Named("View".into())
        );
    }
}

#[test]
fn items_are_enabled_per_route() {
    let cast = enabled(ctx(RouteKind::Cast));
    assert!(on(&cast, "toss") && on(&cast, "toss-all") && on(&cast, "new-reading"));
    assert!(!on(&cast, "copy-chat") && !on(&cast, "export-pdf") && !on(&cast, "delete"));
    assert!(!on(&cast, "prev-hexagram"));

    let reading = enabled(ctx(RouteKind::Reading));
    assert!(
        on(&reading, "copy-chat")
            && on(&reading, "export-pdf")
            && on(&reading, "export-markdown")
            && on(&reading, "delete")
    );
    assert!(on(&reading, "copy-question"));
    assert!(!on(&reading, "toss") && !on(&reading, "next-hexagram"));
    let untitled = enabled(MenuCtx {
        has_question: false,
        ..ctx(RouteKind::Reading)
    });
    assert!(!on(&untitled, "copy-question"));

    let hexagram = enabled(ctx(RouteKind::Hexagram));
    assert!(
        on(&hexagram, "copy-chat")
            && on(&hexagram, "prev-hexagram")
            && on(&hexagram, "next-hexagram")
    );
    assert!(!on(&hexagram, "export-pdf") && !on(&hexagram, "delete"));

    let library = enabled(ctx(RouteKind::Library));
    assert!(on(&library, "library") && on(&library, "search"));
    assert!(!on(&library, "copy-chat"));

    let tossing = enabled(MenuCtx {
        can_toss: false,
        ..ctx(RouteKind::Cast)
    });
    assert!(!on(&tossing, "toss"));

    let modal = enabled(MenuCtx {
        modal: true,
        ..ctx(RouteKind::Reading)
    });
    assert!(
        modal.iter().all(|(_, e)| !e),
        "a dialog disables every item"
    );
}

#[test]
fn menu_context_follows_the_app() {
    let mut rt = runtime();
    assert_eq!(menus::ctx(&rt.state).route, RouteKind::Cast);
    rt.update(|ui, _| {
        history::backdrop(ui);
        scene::two(ui);
    });
    rt.frame(1.0 / 60.0);
    let c = menus::ctx(&rt.state);
    assert_eq!(c.route, RouteKind::Reading);
    assert!(c.has_question);
    rt.update(|ui, _| ui.dialog = Some(Dialog::Settings));
    assert!(menus::ctx(&rt.state).modal);
    // A disabled item does nothing when picked.
    assert!(!menu(&mut rt, "export-pdf"));
}

#[test]
fn menu_picks_navigate_and_act() {
    let mut rt = runtime();
    assert!(menu(&mut rt, "library"));
    assert_eq!(rt.state.route, Route::Library);
    assert!(menu(&mut rt, "new-reading"));
    assert_eq!(rt.state.route, Route::Cast);
    assert!(menu(&mut rt, "settings"));
    assert_eq!(rt.state.dialog, Some(Dialog::Settings));
    rt.update(|ui, _| ui.dialog = None);
    rt.update(|ui, _| crate::actions::open_hexagram(ui, 64));
    assert!(menu(&mut rt, "next-hexagram"));
    assert_eq!(rt.state.route, Route::Hexagram(1));
    assert!(menu(&mut rt, "prev-hexagram"));
    assert_eq!(rt.state.route, Route::Hexagram(64));
    assert!(menu(&mut rt, "copy-chat"));
    assert!(rt.state.last_copied.is_some());
}

/// Test 13: ⌘N, ⌘L, ⌘T through the menu; Space (not in the question field) and the arrows
/// through key events; and nothing fires twice.
#[test]
fn keyboard_shortcuts() {
    let mut rt = runtime();
    // Space tosses, but not while the question field has focus.
    rt.update(|_, tx| tx.focus("cast/question", true));
    rt.frame(1.0 / 60.0);
    press(&mut rt, Key::Text(" ".into()));
    advance(&mut rt, 2.0);
    assert_eq!(rt.state.cast.partial.len(), 0, "Space types in the field");
    rt.update(|_, tx| tx.blur());
    rt.frame(1.0 / 60.0);
    press(&mut rt, Key::Text(" ".into()));
    advance(&mut rt, 2.0);
    assert_eq!(rt.state.cast.partial.len(), 1);
    // ⌘T from the menu adds exactly one line, and the key chord alone no longer does (the
    // menu owns it).
    rt.key(KeyEvent {
        key: Key::Command('t'),
        mods: Mods {
            cmd: true,
            ..Mods::NONE
        },
    });
    advance(&mut rt, 2.0);
    assert_eq!(rt.state.cast.partial.len(), 1, "no double firing");
    assert!(menu(&mut rt, "toss"));
    advance(&mut rt, 2.0);
    assert_eq!(rt.state.cast.partial.len(), 2);
    // ⌘L and ⌘N.
    assert!(menu(&mut rt, "library"));
    assert_eq!(rt.state.route, Route::Library);
    assert!(menu(&mut rt, "new-reading"));
    assert_eq!(rt.state.route, Route::Cast);
    // ← and → on a hexagram page.
    rt.update(|ui, _| crate::actions::open_hexagram(ui, 5));
    advance(&mut rt, 0.6);
    press(&mut rt, Key::Right);
    assert_eq!(rt.state.route, Route::Hexagram(6));
    press(&mut rt, Key::Left);
    press(&mut rt, Key::Left);
    assert_eq!(rt.state.route, Route::Hexagram(4));
}

#[test]
fn manual_keys_still_add_lines() {
    let mut rt = runtime();
    rt.update(|ui, _| {
        crate::actions::set_default_method(ui, iching::CastMethod::Manual);
        ui.cast = crate::screens::cast::machine::CastScreen::new(iching::CastMethod::Manual);
    });
    rt.frame(1.0 / 60.0);
    press(&mut rt, Key::Text("9".into()));
    advance(&mut rt, 1.0);
    assert_eq!(rt.state.cast.partial.len(), 1);
}
