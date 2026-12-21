//! TESTING §2 tests 11 (settings apply) and 15 (reduced motion), settings persistence and the
//! About copy.

use super::*;
use crate::actions;
use crate::scenes::{history, reading as scene};
use crate::state::{AnimationSpeed, Appearance, Dialog, TextSize};
use crate::store::{Store, settings_io};
use iching::CastMethod;

fn open_settings(rt: &mut Runtime<Ui>) {
    tap(rt, "sidebar/settings");
    advance(rt, 0.4);
    assert_eq!(rt.state.dialog, Some(Dialog::Settings));
}

#[test]
fn settings_apply() {
    let mut rt = tall_runtime();
    rt.update(|ui, _| {
        history::backdrop(ui);
        scene::two(ui);
    });
    advance(&mut rt, 0.6);
    assert!(rt.find("callout/info").is_some(), "emphasis starts on");
    open_settings(&mut rt);
    // Emphasis off: the callout leaves the tree.
    tap(&mut rt, "settings/emphasis");
    advance(&mut rt, 0.4);
    assert!(!rt.state.settings.emphasis);
    assert!(rt.find("callout/info").is_none(), "callout is gone");
    // Appearance Dark: the setting and the theme.
    rt.update(|ui, tx| actions::set_appearance(ui, tx, Appearance::Dark));
    rt.frame(1.0 / 60.0);
    assert_eq!(rt.state.settings.appearance, Appearance::Dark);
    assert!(actions::is_dark(rt.state.settings.appearance, false));
    assert!(!actions::is_dark(Appearance::Light, true));
    assert!(actions::is_dark(Appearance::System, true));
    // Text size and animation reach the theme.
    rt.update(|ui, _| {
        actions::set_text_size(ui, TextSize::Large);
        actions::set_animation(ui, AnimationSpeed::Brisk);
    });
    let th = crate::theme::Theme::new(true, &rt.state.settings);
    assert_eq!(th.t.body.size, 18.0);
    assert_ne!(
        th.motion.smooth,
        crate::theme::Motion::new(AnimationSpeed::Normal).smooth
    );
    // Done closes.
    tap(&mut rt, "settings/done");
    assert_eq!(rt.state.dialog, None);
}

#[test]
fn default_method_applies_to_the_next_cast() {
    let mut rt = runtime();
    rt.update(|ui, _| actions::set_default_method(ui, CastMethod::YarrowOdds));
    assert_eq!(rt.state.cast.method(), CastMethod::YarrowOdds);
    // A cast under way keeps its own method.
    rt.update(|ui, _| actions::set_default_method(ui, CastMethod::ThreeCoins));
    assert_eq!(rt.state.settings.method, CastMethod::ThreeCoins);
}

#[test]
fn about_opens_from_settings_and_holds_the_copy() {
    let mut rt = tall_runtime();
    open_settings(&mut rt);
    tap(&mut rt, "settings/about");
    advance(&mut rt, 0.4);
    assert_eq!(rt.state.dialog, Some(Dialog::About));
    let j = rt.accessibility_json().to_string();
    for needle in [
        concat!("Version ", env!("CARGO_PKG_VERSION")),
        "fresh randomness from your operating system's cryptographic random number generator",
        "FateTown (fatetown.com), CC BY 4.0",
        "Built with Rune by Anomaly (MIT)",
        "Made by Oliver James",
        "James Legge",
        "Inter by Rasmus Andersson",
        "Simple I Ching",
        "Jess Hewitt",
    ] {
        assert!(j.contains(needle), "{needle}");
    }
    tap(&mut rt, "about/done");
    assert_eq!(rt.state.dialog, None);
}

#[test]
fn about_randomness_copy_is_the_randomness_doc() {
    let doc = include_str!("../../docs/RANDOMNESS.md");
    let quoted: String = doc
        .lines()
        .skip_while(|l| !l.starts_with("## 6."))
        .skip(1)
        .filter_map(|l| l.strip_prefix("> "))
        .collect::<Vec<_>>()
        .join(" ");
    assert_eq!(quoted, crate::copy::ABOUT_RANDOMNESS);
}

#[test]
fn changes_save_through_the_serial_writer() {
    let dir = temp_dir("settings");
    let dirs = rune::dirs::AppDirs::rooted(&dir, crate::store::APP_ID);
    let store = Store::Disk(dirs.clone());
    let mut rt = runtime_on(store.clone());
    rt.update(|ui, tx| {
        actions::set_appearance(ui, tx, Appearance::Light);
        actions::set_text_size(ui, TextSize::Small);
        actions::set_emphasis(ui, false);
    });
    assert_eq!(rt.state.persist.settings_saves, 3);
    let want = rt.state.settings.clone();
    wait_for(&mut rt, "the settings file", |_| {
        settings_io::load(&store) == want
    });
    // A fresh start reads them back.
    let again = Ui::with_store(store, None);
    assert_eq!(again.settings, want);
    let _ = std::fs::remove_dir_all(dir);
}

/// The test view: the app's own, under Reduce Motion.
fn reduced_view(ui: &Ui, cx: &mut rune::Cx<Ui>) -> rune::El {
    cx.reduced_motion(true);
    crate::app::view(ui, cx)
}

/// Test 15: under Reduce Motion the coins do not jump or spin, and the toss still completes.
#[test]
fn reduced_motion_flip() {
    let mut calm =
        crate::app::build_with_view(reduced_view).headless_runtime(SIZE, Env::new(false, 1.0));
    let mut lively = crate::app::build().headless_runtime(SIZE, Env::new(false, 1.0));
    for rt in [&mut calm, &mut lively] {
        rt.update(|ui, _| ui.random_override = Some(Box::new(SeededRandom::new(7))));
        rt.frame(0.0);
    }
    tap(&mut calm, "cast/toss");
    tap(&mut lively, "cast/toss");
    let (mut calm_air, mut lively_air) = (false, false);
    for _ in 0..90 {
        calm.frame(1.0 / 60.0);
        lively.frame(1.0 / 60.0);
        calm_air |= calm.state.cast.air;
        lively_air |= lively.state.cast.air;
    }
    assert!(calm.state.reduced_motion.get());
    assert!(!calm_air, "no jump under Reduce Motion");
    assert!(lively_air, "the normal toss jumps");
    assert_eq!(calm.state.cast.partial.len(), 1, "the toss still completes");
    assert!(!calm.state.cast.air);
    assert_eq!(
        calm.state.cast.partial.tosses(),
        lively.state.cast.partial.tosses()
    );
}
