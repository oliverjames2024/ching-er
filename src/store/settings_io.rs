//! Settings through `rune::prefs` (ARCHITECTURE §5). Loaded synchronously at startup (a tiny
//! file, read before the first frame, as the architecture allows) and saved on a task thread.

use super::{Persist, Store};
use crate::state::{AnimationSpeed, Appearance, Settings, TextSize};
use iching::{CastMethod, Translation};
use rune::prefs::Prefs;
use std::path::PathBuf;
use std::sync::mpsc::{Sender, channel};
use std::sync::{Arc, Mutex};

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

fn translation(t: Translation) -> &'static str {
    match t {
        Translation::Wilhelm => "wilhelm",
        Translation::Legge => "legge",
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
    // A file from before M9 has no key: Wilhelm.
    if let Some(v) = prefs.get::<String>("translation") {
        into.translation = match v.as_str() {
            "legge" => Translation::Legge,
            _ => Translation::Wilhelm,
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
    prefs.set("text_size", text_size(s.text_size))?;
    prefs.set("translation", translation(s.translation))
}

/// The latest settings waiting for the writer thread (latest wins, writes are serial).
pub struct Writer {
    slot: Arc<Mutex<Option<(PathBuf, Settings)>>>,
    wake: Sender<()>,
}

fn spawn_writer() -> Option<Writer> {
    let slot: Arc<Mutex<Option<(PathBuf, Settings)>>> = Arc::default();
    let (wake, rx) = channel::<()>();
    let worker = slot.clone();
    rune::task::serve("settings-writer", rx, move |()| {
        let job = worker.lock().unwrap_or_else(|e| e.into_inner()).take();
        if let Some((file, settings)) = job {
            // Failures are dropped: the new values are still in effect for this run.
            let _ = write(file, &settings);
        }
        std::ops::ControlFlow::Continue(())
    })
    .ok()?;
    Some(Writer { slot, wake })
}

/// Saves the settings off the UI thread through one serial worker. `Memory` only counts.
pub fn schedule(persist: &mut Persist, store: &Store, settings: &Settings) {
    persist.settings_saves += 1;
    let Some(file) = path(store) else { return };
    if persist.settings_writer.is_none() {
        persist.settings_writer = spawn_writer();
    }
    if let Some(w) = &persist.settings_writer {
        *w.slot.lock().unwrap_or_else(|e| e.into_inner()) = Some((file, settings.clone()));
        let _ = w.wake.send(());
    }
}
