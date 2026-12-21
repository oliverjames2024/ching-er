//! The notes field (SPEC §4): a text area on the card surface, autosaved 600 ms after the last
//! keystroke by `actions::notes_changed` and its timer.

use super::Ctx;
use crate::actions;
use crate::components::section::section_label;
use crate::copy;
use crate::state::Ui;
use crate::theme::{metrics, surface::surface};
use rune::{El, Tx, col};
use rune_kit::TextArea;

pub fn notes(ctx: &Ctx) -> El {
    let th = ctx.th;
    let area = TextArea::new(&ctx.ui.notes.edit)
        .placeholder(copy::NOTES_PLACEHOLDER)
        .label(copy::NOTES_LABEL)
        .plain()
        .return_inserts_newline(true)
        .auto_grow(4, 14)
        .width(None)
        .on_edit(|s: &mut Ui| &mut s.notes.edit)
        .on_change(|s: &mut Ui, tx: &mut Tx| actions::notes_changed(s, tx))
        .build(&th.kit)
        .key("reading/notes");
    col()
        .w_full()
        .gap(metrics::SPACE[3])
        .child(section_label(th, copy::NOTES_LABEL))
        .child(
            surface(col().w_full().radius(metrics::RADIUS_LG), th).child(
                col()
                    .w_full()
                    .px(metrics::SPACE[5])
                    .py(metrics::SPACE[4])
                    .child(area),
            ),
        )
}
