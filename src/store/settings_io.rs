//! Settings through `rune::prefs` (ARCHITECTURE §5). Loaded synchronously at startup (a tiny
//! file, read before the first frame, as the architecture allows) and saved on a task thread.

use super::Store;
use crate::state::{AnimationSpeed, Appearance, Settings, TextSize};
use iching::CastMethod;
use rune::prefs::Prefs;
use std::path::PathBuf;

pub const FILE: &str = "prefs.json";

fn path(store: &Store) -> Option<PathBuf> {
    match store {
        Store::Disk(dirs) => Some(dirs.config().join(FILE)),
        Store::Memory => None,
    }
}

fn appearance(a: Appearance) -> &'static str {
    match a {
        Appearance::System => "system",
        Appearance::Light => "light",
        Appearance::Dark => "dark",
    }
}

fn method(m: CastMethod) -> &'static str {
    match m {
        CastMethod::ThreeCoins => "three_coins",
        CastMethod::YarrowOdds => "yarrow_odds",
        CastMethod::Manual => "manual",
    }
}

fn animation(a: AnimationSpeed) -> &'static str {
    match a {
        AnimationSpeed::Relaxed => "relaxed",
        AnimationSpeed::Normal => "normal",
        AnimationSpeed::Brisk => "brisk",
    }
}

fn text_size(t: TextSize) -> &'static str {
    match t {
        TextSize::Small => "small",
        TextSize::Medium => "medium",
        TextSize::Large => "large",
    }
}

fn apply(prefs: &Prefs, into: &mut Settings) {
    if let Some(v) = prefs.get::<String>("appearance") {
        into.appearance = match v.as_str() {
            "light" => Appearance::Light,
            "dark" => Appearance::Dark,
            _ => Appearance::System,
        };
    }
    if let Some(v) = prefs.get::<String>("method") {
        into.method = match v.as_str() {
            "yarrow_odds" => CastMethod::YarrowOdds,
            "manual" => CastMethod::Manual,
            _ => CastMethod::ThreeCoins,
        };
    }
    if let Some(v) = prefs.get::<String>("animation") {
        into.animation = match v.as_str() {
            "relaxed" => AnimationSpeed::Relaxed,
            "brisk" => AnimationSpeed::Brisk,
            _ => AnimationSpeed::Normal,
        };
    }
    if let Some(v) = prefs.get::<bool>("emphasis") {
        into.emphasis = v;
    }
    if let Some(v) = prefs.get::<String>("text_size") {
        into.text_size = match v.as_str() {
            "small" => TextSize::Small,
            "large" => TextSize::Large,
            _ => TextSize::Medium,
        };
    }
}

/// The saved settings, or the defaults for anything unset. `Memory` always gives the defaults.
pub fn load(store: &Store) -> Settings {
    let mut settings = Settings::default();
    if let Some(file) = path(store) {
        apply(&Prefs::at(file), &mut settings);
    }
    settings
}

/// Writes every key. Blocks on the disk: call it from a task thread.
pub fn write(file: PathBuf, s: &Settings) -> Result<(), rune::prefs::PrefsError> {
    let mut prefs = Prefs::at(file);
    prefs.set("appearance", appearance(s.appearance))?;
    prefs.set("method", method(s.method))?;
    prefs.set("animation", animation(s.animation))?;
    prefs.set("emphasis", &s.emphasis)?;
    prefs.set("text_size", text_size(s.text_size))
}

/// Saves the settings off the UI thread. `Memory` does nothing. Failures are dropped: the new
/// values are still in effect for this run.
pub fn save(store: &Store, settings: &Settings) {
    let Some(file) = path(store) else { return };
    let settings = settings.clone();
    let _ = rune::task::spawn("save settings", move || {
        let _ = write(file, &settings);
    });
}
