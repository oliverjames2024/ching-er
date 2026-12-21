//! M9: the translation setting, Wilhelm's commentary and the Legge fallback.

use super::*;
use crate::actions;
use crate::components::commentary::slot;
use crate::scenes::{history, reading as scene};
use crate::state::Route;
use crate::store::{Store, settings_io};
use iching::Translation;
use rune::prefs::Prefs;

fn open_reading(rt: &mut Runtime<Ui>) {
    rt.update(|ui, _| {
        history::backdrop(ui);
        scene::two(ui);
    });
    advance(rt, 0.6);
}

fn tree(rt: &Runtime<Ui>) -> String {
    rt.accessibility_json().to_string()
}

#[test]
fn missing_key_means_wilhelm() {
    let dir = temp_dir("migrate");
    let dirs = rune::dirs::AppDirs::rooted(&dir, crate::store::APP_ID);
    let file = dirs.config().join(settings_io::FILE);
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    // A file written before M9: other keys, no translation.
    Prefs::at(file.clone()).set("appearance", "dark").unwrap();
    let s = settings_io::load(&Store::Disk(dirs.clone()));
    assert_eq!(s.translation, Translation::Wilhelm);
    assert_eq!(s.appearance, crate::state::Appearance::Dark);
    Prefs::at(file).set("translation", "legge").unwrap();
    assert_eq!(
        settings_io::load(&Store::Disk(dirs)).translation,
        Translation::Legge
    );
    assert_eq!(Ui::default().settings.translation, Translation::Wilhelm);
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn switching_translation_updates_the_open_reading() {
    let mut rt = tall_runtime();
    open_reading(&mut rt);
    let toggle = format!("{}-trigger", slot("reading", 3, "judgment"));
    assert!(
        rt.find(&toggle).is_some(),
        "Wilhelm shows the commentary toggle"
    );
    assert!(tree(&rt).contains("sublime success"));
    assert!(!tree(&rt).contains("Kun (indicates"));
    rt.update(|ui, _| actions::set_translation(ui, Translation::Legge));
    advance(&mut rt, 0.4);
    assert!(rt.find(&toggle).is_none(), "no commentary UI for Legge");
    assert!(!tree(&rt).contains("Commentary"));
    assert!(tree(&rt).contains("Kun (indicates"));
    rt.update(|ui, _| actions::set_translation(ui, Translation::Wilhelm));
    advance(&mut rt, 0.4);
    assert!(rt.find(&toggle).is_some());
}

#[test]
fn commentary_is_collapsed_and_toggles() {
    let mut rt = tall_runtime();
    open_reading(&mut rt);
    let key = slot("reading", 3, "judgment");
    assert!(!rt.state.commentary_open.contains(&key));
    assert!(!tree(&rt).contains("Times of becoming are difficult"));
    tap(&mut rt, &format!("{key}-trigger"));
    advance(&mut rt, 0.6);
    assert!(rt.state.commentary_open.contains(&key));
    assert!(tree(&rt).contains("Times of becoming are difficult"));
    tap(&mut rt, &format!("{key}-trigger"));
    advance(&mut rt, 0.6);
    assert!(!rt.state.commentary_open.contains(&key));
}

#[test]
fn hexagram_page_overview_is_wilhelm_only() {
    let mut rt = tall_runtime();
    rt.update(|ui, _| {
        history::backdrop(ui);
        ui.route = Route::Hexagram(3);
    });
    advance(&mut rt, 0.6);
    assert!(rt.find("hexagram/overview").is_some());
    rt.update(|ui, _| actions::set_translation(ui, Translation::Legge));
    advance(&mut rt, 0.4);
    assert!(rt.find("hexagram/overview").is_none());
    assert!(!tree(&rt).contains("Commentary"));
}

#[test]
fn copy_for_chat_follows_the_translation() {
    let mut rt = runtime();
    rt.update(|ui, _| {
        history::backdrop(ui);
        scene::two(ui);
        actions::set_translation(ui, Translation::Legge);
    });
    advance(&mut rt, 0.6);
    tap(&mut rt, "reading/copy");
    let copied = rt.state.last_copied.clone().unwrap();
    assert!(copied.ends_with("James Legge's translation of the I Ching, 1882.)\n"));
}
