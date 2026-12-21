use super::*;
use crate::scenes::reading as scene;
use crate::state::{LibraryMode, Route};
use iching::export;

fn library(rt: &mut Runtime<Ui>) {
    rt.update(|ui, _| ui.route = Route::Library);
    advance(rt, 0.6);
}

fn has(rt: &Runtime<Ui>, n: u8) -> bool {
    rt.find(&format!("library/tile/{n}")).is_some()
}

#[test]
fn library_search_filters() {
    let mut rt = runtime();
    library(&mut rt);
    assert!((1..=64).all(|n| rt.find(&format!("library/tile/{n}")).is_some() || n > 20));
    rt.update(|ui, _| ui.search.library.replace_text("kun"));
    advance(&mut rt, 1.0);
    assert!(has(&rt, 2) && has(&rt, 47));
    assert!(!has(&rt, 1) && !has(&rt, 30));
    rt.update(|ui, _| ui.search.library.replace_text("64"));
    advance(&mut rt, 1.0);
    assert!(has(&rt, 64));
    assert!((1..64).all(|n| !has(&rt, n)));
}

#[test]
fn matrix_dims_misses_instead_of_removing() {
    let mut rt = runtime();
    library(&mut rt);
    rt.update(|ui, _| {
        ui.library_mode = LibraryMode::Matrix;
        ui.search.library.replace_text("64");
    });
    advance(&mut rt, 1.0);
    for n in 1..=64u8 {
        assert!(rt.find(&format!("library/cell/{n}")).is_some(), "cell {n}");
    }
}

#[test]
fn tile_opens_detail_and_back_returns() {
    let mut rt = runtime();
    library(&mut rt);
    tap(&mut rt, "library/tile/3");
    assert_eq!(rt.state.route, Route::Hexagram(3));
    advance(&mut rt, 0.6);
    tap(&mut rt, "hexagram/back");
    assert_eq!(rt.state.route, Route::Library);
}

#[test]
fn figure_click_opens_detail_and_back_returns_to_the_reading() {
    let mut rt = runtime();
    rt.update(|ui, _| {
        scene::add(ui, 1, [7, 8, 8, 6, 7, 8], "Q", "");
    });
    advance(&mut rt, 0.6);
    tap(&mut rt, "reading/open/3");
    assert_eq!(rt.state.route, Route::Hexagram(3));
    advance(&mut rt, 0.6);
    tap(&mut rt, "hexagram/back");
    assert_eq!(rt.state.route, Route::Reading(scene::id(1)));
}

#[test]
fn prev_next_wrap_and_arrow_keys() {
    let mut rt = tall_runtime();
    rt.update(|ui, _| crate::actions::open_hexagram(ui, 64));
    advance(&mut rt, 0.6);
    tap(&mut rt, "hexagram/next");
    assert_eq!(rt.state.route, Route::Hexagram(1));
    advance(&mut rt, 0.6);
    tap(&mut rt, "hexagram/foot-prev");
    assert_eq!(rt.state.route, Route::Hexagram(64));
    advance(&mut rt, 0.6);
    press(&mut rt, Key::Right);
    assert_eq!(rt.state.route, Route::Hexagram(1));
    press(&mut rt, Key::Left);
    assert_eq!(rt.state.route, Route::Hexagram(64));
}

#[test]
fn hexagram_copy_for_chat() {
    let mut rt = runtime();
    rt.update(|ui, _| crate::actions::open_hexagram(ui, 3));
    advance(&mut rt, 0.6);
    tap(&mut rt, "hexagram/copy");
    let want = export::hexagram_chat(rt.state.lib, rt.state.settings.translation, 3);
    assert_eq!(rt.state.last_copied.as_deref(), Some(want.as_str()));
    assert!(rt.state.toast.is_some());
}
