//! The settings dialog (SPEC §7): one grouped card of rows, a footer with "About Ching-er" and
//! the default Done button.

use crate::actions;
use crate::components::section::group;
use crate::copy;
use crate::state::{AnimationSpeed, Appearance, Dialog, TextSize, Ui};
use crate::theme::{Theme, metrics};
use iching::{CastMethod, Translation, labels};
use rune::{Color, El, Key, KeyEvent, Tx, col, row, text};
use rune_kit::{
    Button, ButtonVariant, Dialog as KitDialog, Link, LinkVariant, SegmentedControl, Select,
    SelectAppearance, SelectOption, Switch,
};

const WIDTH: f32 = 460.0;
const METHODS: [(CastMethod, &str); 3] = [
    (CastMethod::ThreeCoins, "three_coins"),
    (CastMethod::YarrowOdds, "yarrow_odds"),
    (CastMethod::Manual, "manual"),
];
const TRANSLATIONS: [(Translation, &str, &str); 2] = [
    (Translation::Wilhelm, "wilhelm", copy::TRANSLATION_WILHELM),
    (Translation::Legge, "legge", copy::TRANSLATION_LEGGE),
];
const APPEARANCES: [Appearance; 3] = [Appearance::System, Appearance::Light, Appearance::Dark];
const SPEEDS: [AnimationSpeed; 3] = [
    AnimationSpeed::Relaxed,
    AnimationSpeed::Normal,
    AnimationSpeed::Brisk,
];
const SIZES: [TextSize; 3] = [TextSize::Small, TextSize::Medium, TextSize::Large];

/// A settings row: the label (and optional help) on the left, the control on the right.
fn setting_row(th: &Theme, label: &str, help: Option<&str>, control: El) -> El {
    let mut names = col()
        .grow(1.0)
        .min_w(0.0)
        .gap(metrics::SPACE[1])
        .child(text(label).font(th.t.ui).color(th.c.ink));
    if let Some(h) = help {
        names = names.child(
            text(h)
                .font(th.t.meta)
                .color(th.c.ink_muted)
                .wrap()
                .w_full(),
        );
    }
    row()
        .w_full()
        .min_h(48.0)
        .px(metrics::SPACE[6])
        .py(metrics::SPACE[4])
        .gap(metrics::SPACE[6])
        .items_center()
        .child(names)
        .child(control)
}

fn segmented<T: Copy + PartialEq + 'static>(
    th: &Theme,
    key: &str,
    label: &str,
    names: [&str; 3],
    all: [T; 3],
    current: T,
    set: fn(&mut Ui, &mut Tx, T),
) -> El {
    let selected = all.iter().position(|v| *v == current);
    SegmentedControl::new(&names, selected)
        .key(key)
        .label(label)
        .fit()
        .on_pick(move |ui: &mut Ui, i: usize, tx: &mut Tx| set(ui, tx, all[i]))
        .build(&th.kit)
}

fn method_select(ui: &Ui, th: &Theme, layer: &mut Vec<El>) -> El {
    let options: Vec<SelectOption> = METHODS
        .iter()
        .map(|(m, id)| SelectOption::new(*id, labels::method_title(*m)))
        .collect();
    let current = METHODS
        .iter()
        .find(|(m, _)| *m == ui.settings.method)
        .map(|(_, id)| *id);
    Select::options("settings/method", &options)
        .appearance(SelectAppearance::Field)
        .width(176.0)
        .label(copy::METHOD_LABEL)
        .current(current)
        .open_state(&ui.settings_picker, |s: &mut Ui| &mut s.settings_picker)
        .on_choose(|s: &mut Ui, choice: &str, _tx: &mut Tx| {
            if let Some((m, _)) = METHODS.iter().find(|(_, id)| *id == choice) {
                actions::set_default_method(s, *m);
            }
        })
        .build(&th.kit, layer)
        .key("settings/method-select")
}

fn translation_select(ui: &Ui, th: &Theme, layer: &mut Vec<El>) -> El {
    let options: Vec<SelectOption> = TRANSLATIONS
        .iter()
        .map(|(_, id, name)| SelectOption::new(*id, *name))
        .collect();
    let current = TRANSLATIONS
        .iter()
        .find(|(t, _, _)| *t == ui.settings.translation)
        .map(|(_, id, _)| *id);
    Select::options("settings/translation", &options)
        .appearance(SelectAppearance::Field)
        .width(200.0)
        .label(copy::TRANSLATION)
        .current(current)
        .open_state(&ui.translation_picker, |s: &mut Ui| {
            &mut s.translation_picker
        })
        .on_choose(|s: &mut Ui, choice: &str, _tx: &mut Tx| {
            if let Some((t, _, _)) = TRANSLATIONS.iter().find(|(_, id, _)| *id == choice) {
                actions::set_translation(s, *t);
            }
        })
        .build(&th.kit, layer)
        .key("settings/translation-select")
}

fn body(ui: &Ui, th: &Theme, layer: &mut Vec<El>) -> El {
    let s = &ui.settings;
    let emphasis = Switch::new(s.emphasis)
        .key("settings/emphasis")
        .label(copy::EMPHASIS)
        .hide_label()
        .on_toggle(|ui: &mut Ui| {
            let on = !ui.settings.emphasis;
            actions::set_emphasis(ui, on);
        })
        .build(&th.kit);
    group(
        th,
        vec![
            setting_row(
                th,
                copy::APPEARANCE,
                None,
                segmented(
                    th,
                    "settings/appearance",
                    copy::APPEARANCE,
                    copy::APPEARANCE_OPTIONS,
                    APPEARANCES,
                    s.appearance,
                    actions::set_appearance,
                ),
            ),
            setting_row(th, copy::METHOD_LABEL, None, method_select(ui, th, layer)),
            setting_row(
                th,
                copy::ANIMATION,
                None,
                segmented(
                    th,
                    "settings/animation",
                    copy::ANIMATION,
                    copy::ANIMATION_OPTIONS,
                    SPEEDS,
                    s.animation,
                    |ui, _, v| actions::set_animation(ui, v),
                ),
            ),
            setting_row(th, copy::EMPHASIS, Some(copy::EMPHASIS_HELP), emphasis),
            setting_row(
                th,
                copy::TRANSLATION,
                None,
                translation_select(ui, th, layer),
            ),
            setting_row(
                th,
                copy::TEXT_SIZE,
                None,
                segmented(
                    th,
                    "settings/text-size",
                    copy::TEXT_SIZE,
                    copy::TEXT_SIZE_OPTIONS,
                    SIZES,
                    s.text_size,
                    |ui, _, v| actions::set_text_size(ui, v),
                ),
            ),
        ],
    )
}

fn footer(th: &Theme) -> El {
    let about = Link::new(copy::ABOUT_LINK)
        .variant(LinkVariant::Muted)
        .on_press(actions::open_about)
        .build(&th.kit)
        .key("settings/about");
    let done = Button::new(copy::DONE)
        .variant(ButtonVariant::Contrast)
        .shortcut(crate::keys::enter())
        .on_press(actions::cancel_dialog)
        .build(&th.kit)
        .key("settings/done");
    row()
        .w_full()
        .items_center()
        .justify_between()
        .py(metrics::SPACE[1])
        .child(about)
        .child(done)
}

pub fn mount(ui: &Ui, th: &Theme, layer: &mut Vec<El>) {
    let content = body(ui, th, layer);
    KitDialog::new("settings", copy::SETTINGS)
        .width(WIDTH)
        .fit()
        .body_padded(true)
        .footer_fill(Color::TRANSPARENT)
        .open(ui.dialog == Some(Dialog::Settings))
        .on_close(actions::cancel_dialog)
        .on_key(|ui: &mut Ui, e: &KeyEvent, _tx: &mut Tx| {
            let done = e.key == Key::Enter
                && !e.mods.cmd
                && !ui.settings_picker.is_open()
                && !ui.translation_picker.is_open();
            if done {
                actions::cancel_dialog(ui);
            }
            done
        })
        .child(content)
        .footer(footer(th))
        .build(&th.kit, layer);
}
