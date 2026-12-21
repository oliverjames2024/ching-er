use super::*;
use crate::scenes::{history, reading as scene};
use crate::state::{Dialog, Route};
use iching::ReadingId;

fn rid(n: u32) -> ReadingId {
    scene::id(n)
}

fn rows(rt: &Runtime<Ui>, ns: &[u32]) -> Vec<bool> {
    ns.iter()
        .map(|n| rt.find(&format!("history/row/{}", rid(*n).0)).is_some())
        .collect()
}

fn search(rt: &mut Runtime<Ui>, q: &'static str) {
    rt.update(move |ui, _| ui.search.sidebar.replace_text(q));
    advance(rt, 0.6);
}

fn three(rt: &mut Runtime<Ui>) {
    rt.update(|ui, _| {
        // Hexagram 1, 2 and 3 (7 8 8 6 7 8).
        scene::add(ui, 1, [7; 6], "Should I change jobs?", "");
        scene::add(ui, 2, [8; 6], "", "a walk on the mountain");
        scene::add(ui, 3, [7, 8, 8, 6, 7, 8], "Where next?", "");
    });
    rt.frame(1.0 / 60.0);
}

#[test]
fn search_filters_by_question_notes_name_pinyin_and_number() {
    let mut rt = runtime();
    three(&mut rt);
    assert_eq!(rows(&rt, &[1, 2, 3]), [true; 3]);
    let cases: [(&'static str, [bool; 3]); 8] = [
        ("JOB", [true, false, false]),
        ("mountain", [false, true, false]),
        ("receptive", [false, true, false]),
        ("difficulty", [false, false, true]),
        ("zhun", [false, false, true]),
        ("ZHŪN", [false, false, true]),
        ("1", [true, false, false]),
        ("3", [false, false, true]),
    ];
    for (q, want) in cases {
        search(&mut rt, q);
        assert_eq!(rows(&rt, &[1, 2, 3]), want, "query {q:?}");
    }
    search(&mut rt, "xyzzy");
    assert_eq!(rows(&rt, &[1, 2, 3]), [false; 3]);
    assert!(rt.find("history/empty").is_some());
    search(&mut rt, "");
    assert_eq!(rows(&rt, &[1, 2, 3]), [true; 3]);
}

#[test]
fn history_groups_use_the_injected_now() {
    let mut rt = runtime();
    rt.update(|ui, _| history::many(ui));
    advance(&mut rt, 0.5);
    for g in ["Today", "Yesterday", "Previous7", "Earlier"] {
        assert!(rt.find(&format!("history/group/{g}")).is_some(), "{g}");
    }
    assert_eq!(rt.state.history.readings.len(), 14);
}

#[test]
fn empty_history_shows_its_message() {
    let rt = runtime();
    assert!(rt.find("history/empty").is_some());
}

#[test]
fn context_menu_delete_asks_then_removes() {
    let mut rt = runtime();
    three(&mut rt);
    let id = rid(2);
    let (x, y) = rt.find(&format!("history/row/{}", id.0)).unwrap();
    rt.secondary_down(x, y);
    rt.secondary_up(x, y);
    rt.frame(1.0 / 60.0);
    let menu = rt.popup_menu().expect("context menu open");
    let titles: Vec<String> = menu
        .entries()
        .iter()
        .filter_map(|e| match e {
            rune::PopupEntry::Item(i) => Some(i.title().to_string()),
            _ => None,
        })
        .collect();
    assert_eq!(titles, ["Copy for chat", "Copy question", "Delete\u{2026}"]);
    rt.resolve_popup(Some("delete")).unwrap();
    advance(&mut rt, 0.3);
    assert_eq!(rt.state.dialog, Some(Dialog::ConfirmDelete(id.clone())));
    tap(&mut rt, "reading/delete-confirm");
    advance(&mut rt, 0.5);
    assert!(rt.state.history.find(&id).is_none());
    assert_eq!(rows(&rt, &[1, 2, 3]), [true, false, true]);
    assert_eq!(
        rt.state.route,
        Route::Reading(rid(3)),
        "other screens stay put"
    );
}

#[test]
fn context_menu_copies_that_reading() {
    let mut rt = runtime();
    three(&mut rt);
    let (x, y) = rt.find(&format!("history/row/{}", rid(1).0)).unwrap();
    rt.secondary_down(x, y);
    rt.secondary_up(x, y);
    rt.frame(1.0 / 60.0);
    rt.resolve_popup(Some("copy-question")).unwrap();
    rt.frame(1.0 / 60.0);
    assert_eq!(
        rt.state.last_copied.as_deref(),
        Some("Should I change jobs?")
    );
}

#[test]
fn arrow_keys_move_the_selection() {
    let mut rt = runtime();
    three(&mut rt);
    // Newest first: 3, 2, 1. Click the top row, then step down and up.
    tap(&mut rt, &format!("history/row/{}", rid(3).0));
    assert_eq!(rt.state.route, Route::Reading(rid(3)));
    press(&mut rt, Key::Down);
    advance(&mut rt, 0.2);
    assert_eq!(rt.state.route, Route::Reading(rid(2)));
    press(&mut rt, Key::Down);
    advance(&mut rt, 0.2);
    assert_eq!(rt.state.route, Route::Reading(rid(1)));
    press(&mut rt, Key::Up);
    advance(&mut rt, 0.2);
    assert_eq!(rt.state.route, Route::Reading(rid(2)));
}

#[test]
fn backspace_on_a_row_asks_to_delete() {
    let mut rt = runtime();
    three(&mut rt);
    tap(&mut rt, &format!("history/row/{}", rid(2).0));
    press(&mut rt, Key::Backspace);
    advance(&mut rt, 0.2);
    assert_eq!(rt.state.dialog, Some(Dialog::ConfirmDelete(rid(2))));
}

#[test]
fn escape_clears_the_search_then_leaves_it() {
    let mut rt = runtime();
    three(&mut rt);
    rt.key(KeyEvent {
        key: Key::Command('f'),
        mods: Mods {
            cmd: true,
            ..Mods::NONE
        },
    });
    advance(&mut rt, 0.2);
    rt.update(|ui, _| ui.search.sidebar.replace_text("job"));
    advance(&mut rt, 0.2);
    press(&mut rt, Key::Escape);
    advance(&mut rt, 0.2);
    assert_eq!(rt.state.search.sidebar.text, "");
    press(&mut rt, Key::Escape);
    advance(&mut rt, 0.2);
    assert!(!rt.state.search.sidebar.focused, "focus left the field");
}

#[test]
fn nav_rows_and_shortcuts_route() {
    let mut rt = runtime();
    tap(&mut rt, "nav/library");
    assert_eq!(rt.state.route, Route::Library);
    tap(&mut rt, "nav/new");
    assert_eq!(rt.state.route, Route::Cast);
    let chord = |c| KeyEvent {
        key: Key::Command(c),
        mods: Mods {
            cmd: true,
            ..Mods::NONE
        },
    };
    rt.key(chord('l'));
    rt.frame(1.0 / 60.0);
    assert_eq!(rt.state.route, Route::Library);
    rt.key(chord('n'));
    rt.frame(1.0 / 60.0);
    assert_eq!(rt.state.route, Route::Cast);
    tap(&mut rt, "sidebar/settings");
    assert_eq!(rt.state.dialog, Some(Dialog::Settings));
}
