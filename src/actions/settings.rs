//! Settings (SPEC §7): each change applies at once and is saved through the serial settings
//! writer, off the UI thread.

use crate::state::{AnimationSpeed, Appearance, Dialog, TextSize, Ui};
use crate::store::settings_io;
use crate::theme::Motion;
use iching::{CastMethod, Translation};
use rune::{ColorScheme, Tx};

fn save(ui: &mut Ui) {
    settings_io::schedule(&mut ui.persist, &ui.store, &ui.settings);
}

fn scheme(a: Appearance) -> ColorScheme {
    match a {
        Appearance::System => ColorScheme::System,
        Appearance::Light => ColorScheme::Light,
        Appearance::Dark => ColorScheme::Dark,
    }
}

/// Whether the UI is dark: the override, or the system's appearance.
pub fn is_dark(a: Appearance, system_dark: bool) -> bool {
    match a {
        Appearance::System => system_dark,
        Appearance::Light => false,
        Appearance::Dark => true,
    }
}

pub fn open_settings(ui: &mut Ui) {
    ui.dialog = Some(Dialog::Settings);
}

pub fn open_about(ui: &mut Ui) {
    ui.dialog = Some(Dialog::About);
}

/// Native chrome follows the choice, and colours animate calmly (M-theme).
pub fn set_appearance(ui: &mut Ui, tx: &mut Tx, a: Appearance) {
    if ui.settings.appearance == a {
        return;
    }
    ui.settings.appearance = a;
    tx.set_color_scheme(scheme(a));
    tx.color_motion(Motion::new(ui.settings.animation).calm);
    save(ui);
}

/// The default method for new casts. A cast under way keeps its own.
pub fn set_default_method(ui: &mut Ui, m: CastMethod) {
    if ui.settings.method == m {
        return;
    }
    ui.settings.method = m;
    if ui.cast.partial.is_empty() {
        super::set_method(ui, m);
    }
    save(ui);
}

pub fn set_animation(ui: &mut Ui, a: AnimationSpeed) {
    ui.settings.animation = a;
    save(ui);
}

pub fn set_emphasis(ui: &mut Ui, on: bool) {
    ui.settings.emphasis = on;
    save(ui);
}

/// The English text shown and exported. Views read it each frame, so open pages follow at once.
pub fn set_translation(ui: &mut Ui, t: Translation) {
    if ui.settings.translation == t {
        return;
    }
    ui.settings.translation = t;
    save(ui);
}

pub fn set_text_size(ui: &mut Ui, t: TextSize) {
    ui.settings.text_size = t;
    save(ui);
}
