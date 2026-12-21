//! Window-level dialogs: delete confirmation (from the sidebar or a reading) and the settings
//! placeholder that M7 replaces.

use crate::actions;
use crate::copy;
use crate::state::{Dialog, Ui};
use crate::theme::{Theme, metrics};
use rune::{El, row};
use rune_kit::{Button, ButtonVariant, Dialog as KitDialog};

pub fn mount(ui: &Ui, th: &Theme, layer: &mut Vec<El>) {
    confirm_delete(ui, th, layer);
    settings_placeholder(ui, th, layer);
}

fn footer(buttons: Vec<El>) -> El {
    row()
        .w_full()
        .padding(metrics::SPACE[5])
        .gap(metrics::SPACE[3])
        .justify_end()
        .children(buttons)
}

/// "Delete this reading?" (SPEC §6).
fn confirm_delete(ui: &Ui, th: &Theme, layer: &mut Vec<El>) {
    let k = &th.kit;
    let buttons = footer(vec![
        Button::new(copy::CANCEL)
            .variant(ButtonVariant::Ghost)
            .on_press(actions::cancel_dialog)
            .build(k)
            .key("reading/delete-cancel"),
        Button::new(copy::DELETE)
            .variant(ButtonVariant::Danger)
            .on_press(actions::confirm_delete)
            .build(k)
            .key("reading/delete-confirm"),
    ]);
    KitDialog::new("reading-delete", copy::DELETE_TITLE)
        .description(copy::DELETE_BODY)
        .width(400.0)
        .fit()
        .open(matches!(ui.dialog, Some(Dialog::ConfirmDelete(_))))
        .on_close(actions::cancel_dialog)
        .child(buttons)
        .build(k, layer);
}

fn settings_placeholder(ui: &Ui, th: &Theme, layer: &mut Vec<El>) {
    let k = &th.kit;
    let buttons = footer(vec![
        Button::new(copy::DONE)
            .variant(ButtonVariant::Contrast)
            .on_press(actions::cancel_dialog)
            .build(k)
            .key("settings/done"),
    ]);
    KitDialog::new("settings", copy::SETTINGS)
        .description(copy::SETTINGS_SOON)
        .width(400.0)
        .fit()
        .open(ui.dialog == Some(Dialog::Settings))
        .on_close(actions::cancel_dialog)
        .child(buttons)
        .build(k, layer);
}
