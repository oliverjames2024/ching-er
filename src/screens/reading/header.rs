//! The reading header: the question, the meta line, and the actions (SPEC §4).

use super::Ctx;
use crate::actions;
use crate::copy;
use crate::state::{Dialog, Ui};
use crate::theme::{Theme, metrics};
use iching::labels::Civil;
use rune::{El, Icon, Tx, col, row, text};
use rune_kit::{
    Button, ButtonVariant, Dialog as KitDialog, IconButton, IconButtonVariant, Menu, MenuItem,
};

/// Three dots, in the kit's own icon format.
static MORE: Icon = Icon {
    name: "ching-more",
    view: 16.0,
    body: r#"<circle cx="3.5" cy="8" r="1.25" fill="currentColor"/><circle cx="8" cy="8" r="1.25" fill="currentColor"/><circle cx="12.5" cy="8" r="1.25" fill="currentColor"/>"#,
};

pub fn header(ctx: &Ctx, layer: &mut Vec<El>) -> El {
    let (th, r) = (ctx.th, ctx.r);
    let question = r.question.trim();
    let title = if question.is_empty() {
        text(copy::UNTITLED)
            .font(th.t.display_italic)
            .color(th.c.ink_muted)
    } else {
        text(copy::quoted(question))
            .font(th.t.display_italic)
            .color(th.c.ink)
    };
    let offset = ctx.ui.clock.utc_offset(r.created_at_ms);
    let civil = Civil::from_ms(r.created_at_ms, offset);
    let mut meta = row().items_center().gap(metrics::SPACE[4]).child(
        text(copy::reading_meta(&civil, r.method))
            .font(th.t.meta)
            .color(th.c.ink_muted),
    );
    if ctx.ui.notes.flash_until.is_some() {
        meta = meta.child(
            text(copy::SAVED)
                .key("reading/saved")
                .font(th.t.meta)
                .color(th.c.jade),
        );
    }
    let titles = col()
        .grow(1.0)
        .min_w(0.0)
        .gap(metrics::SPACE[3])
        .child(title.wrap().w_full().key("reading/title"))
        .child(meta);
    row()
        .key("reading/header")
        .w_full()
        .items_start()
        .gap(metrics::SPACE[6])
        .child(titles)
        .child(actions(ctx.ui, th, !question.is_empty(), layer))
}

fn actions(ui: &Ui, th: &Theme, has_question: bool, layer: &mut Vec<El>) -> El {
    let k = &th.kit;
    let copy_btn = Button::new(copy::COPY_FOR_CHAT)
        .variant(ButtonVariant::Contrast)
        .shortcut(copy::COPY_FOR_CHAT_KEYS)
        .on_press(actions::copy_for_chat)
        .build(k)
        .key("reading/copy");
    let export_btn = Button::new(copy::EXPORT)
        .variant(ButtonVariant::Ghost)
        .shortcut(copy::EXPORT_KEYS)
        .on_press(actions::export_reading)
        .build(k)
        .key("reading/export");
    let trigger = IconButton::new(&MORE)
        .variant(IconButtonVariant::Ghost)
        .label(copy::MORE_ACTIONS)
        .build(k)
        .key("reading/more");
    let menu = Menu::new("reading/menu")
        .label(copy::MORE_ACTIONS)
        .trigger(trigger)
        .open_state(&ui.reading_menu, |s: &mut Ui| &mut s.reading_menu)
        .item(
            MenuItem::new(copy::COPY_QUESTION)
                .key("copy-question")
                .shortcut(copy::COPY_QUESTION_KEYS)
                .disabled(!has_question)
                .on_select_tx(|s: &mut Ui, tx: &mut Tx| actions::copy_question(s, tx)),
        )
        .item(
            MenuItem::new(copy::CAST_AGAIN)
                .key("cast-again")
                .on_select(actions::cast_again),
        )
        .separator()
        .item(
            MenuItem::new(copy::DELETE_READING)
                .key("delete")
                .danger(true)
                .on_select(|s: &mut Ui| actions::request_delete(s)),
        )
        .build(k, layer);
    row()
        .shrink()
        .items_center()
        .gap(metrics::SPACE[2])
        .child(copy_btn)
        .child(export_btn)
        .child(menu)
}

/// "Delete this reading?" (SPEC §6).
pub fn confirm_delete(ui: &Ui, th: &Theme, layer: &mut Vec<El>) {
    let k = &th.kit;
    let buttons = row()
        .w_full()
        .padding(metrics::SPACE[5])
        .gap(metrics::SPACE[3])
        .justify_end()
        .child(
            Button::new(copy::CANCEL)
                .variant(ButtonVariant::Ghost)
                .on_press(actions::cancel_dialog)
                .build(k)
                .key("reading/delete-cancel"),
        )
        .child(
            Button::new(copy::DELETE)
                .variant(ButtonVariant::Danger)
                .on_press(actions::confirm_delete)
                .build(k)
                .key("reading/delete-confirm"),
        );
    KitDialog::new("reading-delete", copy::DELETE_TITLE)
        .description(copy::DELETE_BODY)
        .width(400.0)
        .fit()
        .open(matches!(ui.dialog, Some(Dialog::ConfirmDelete(_))))
        .on_close(actions::cancel_dialog)
        .child(buttons)
        .build(k, layer);
}
