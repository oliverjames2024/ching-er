//! The reading header: the question, the meta line, and the actions (SPEC §4).

use super::Ctx;
use crate::actions;
use crate::components::commentary::verse;
use crate::copy;
use crate::state::Ui;
use crate::theme::{Theme, metrics};
use iching::labels::Civil;
use rune::{El, Icon, Tx, col, row, text};
use rune_kit::{Button, ButtonVariant, IconButton, IconButtonVariant, Menu, MenuItem};

/// Three dots, in the kit's own icon format.
static MORE: Icon = Icon {
    name: "ching-more",
    view: 16.0,
    body: r#"<circle cx="3.5" cy="8" r="1.25" fill="currentColor"/><circle cx="8" cy="8" r="1.25" fill="currentColor"/><circle cx="12.5" cy="8" r="1.25" fill="currentColor"/>"#,
};

/// A question that would make a giant title: several lines, or more than a sentence or two.
fn is_long(question: &str) -> bool {
    question.contains('\n') || question.chars().count() > LONG_QUESTION
}

const LONG_QUESTION: usize = 80;

/// A long question as quiet body text under a small label, its paragraphs and line breaks kept.
fn long_question(th: &Theme, question: &str) -> El {
    let mut body = col().w_full().gap(metrics::SPACE[4]);
    for para in question.split("\n\n").filter(|p| !p.trim().is_empty()) {
        body = body.child(verse(th.t.body, th.c.ink, para.trim()));
    }
    col()
        .w_full()
        .gap(metrics::SPACE[2])
        .mb(metrics::SPACE[2])
        .child(
            text(copy::YOUR_QUESTION)
                .font(th.t.meta)
                .color(th.c.ink_muted),
        )
        .child(body)
}

pub fn header(ctx: &Ctx) -> El {
    let (th, r) = (ctx.th, ctx.r);
    let question = r.question.trim();
    let title = if is_long(question) {
        long_question(th, question)
    } else if question.is_empty() {
        text(copy::UNTITLED)
            .font(th.t.question)
            .color(th.c.ink_muted)
            .wrap()
    } else {
        text(copy::quoted(question))
            .font(th.t.question)
            .color(th.c.ink)
            .wrap()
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
    col()
        .key("reading/header")
        .w_full()
        .gap(metrics::SPACE[3])
        .child(title.w_full().key("reading/title"))
        .child(meta)
}

/// The pane header's actions: Copy (the one primary), Export, and the overflow menu.
pub fn actions(ui: &Ui, th: &Theme, has_question: bool, layer: &mut Vec<El>) -> Vec<El> {
    let k = &th.kit;
    let copy_btn = Button::new(copy::COPY)
        .variant(ButtonVariant::Contrast)
        .shortcut(crate::keys::copy_for_chat())
        .on_press(actions::copy_for_chat)
        .build(k)
        .key("reading/copy")
        .label(copy::COPY_READING);
    let export_btn = Button::new(copy::EXPORT)
        .variant(ButtonVariant::Ghost)
        .build(k)
        .key("reading/export");
    let export = Menu::new("reading/export-menu")
        .label(copy::EXPORT)
        .trigger(export_btn)
        .open_state(&ui.export_menu, |s: &mut Ui| &mut s.export_menu)
        .item(
            MenuItem::new(copy::EXPORT_PDF)
                .key("export-pdf")
                .shortcut(crate::keys::export_pdf())
                .on_select_tx(|s: &mut Ui, tx: &mut Tx| actions::export_pdf(s, tx)),
        )
        .item(
            MenuItem::new(copy::EXPORT_MARKDOWN)
                .key("export-markdown")
                .shortcut(crate::keys::export_markdown())
                .on_select_tx(|s: &mut Ui, tx: &mut Tx| actions::export_markdown(s, tx)),
        )
        .build(k, layer);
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
                .shortcut(crate::keys::copy_question())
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
    vec![copy_btn, export, menu]
}
