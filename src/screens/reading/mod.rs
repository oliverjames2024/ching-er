//! The reading screen (SPEC §4): header, figures, guidance, sections and notes in one column.

mod figures;
mod header;
mod notes;
mod sections;

use super::pane::{Pane, stagger};
use crate::components::callout::callout;
use crate::copy;
use crate::state::Ui;
use crate::theme::{Theme, metrics};
use iching::{Guidance, Hexagram, Reading, ReadingId, Translation};
use rune::{El, col};

/// Everything the section builders share.
pub(super) struct Ctx<'a> {
    pub ui: &'a Ui,
    pub th: &'a Theme,
    pub r: &'a Reading,
    pub primary: &'a Hexagram,
    pub relating: Option<&'a Hexagram>,
    pub guidance: Guidance,
}

impl Ctx<'_> {
    pub fn tr(&self) -> Translation {
        self.ui.settings.translation
    }
}

pub fn pane(ui: &Ui, th: &Theme, id: &ReadingId, layer: &mut Vec<El>) -> Pane {
    let key = format!("reading/{}", id.0);
    let Some(r) = ui.history.find(id) else {
        return Pane::new(key, copy::PANE_READING, col());
    };
    let ctx = Ctx {
        ui,
        th,
        r,
        primary: r.primary_hexagram(ui.lib),
        relating: r.relating_hexagram(ui.lib),
        guidance: r.guidance(ui.lib),
    };

    let mut blocks: Vec<(&str, El)> = Vec::new();
    if ui.settings.emphasis {
        let text = ctx.guidance.copy(ui.lib, r.primary(), r.relating());
        blocks.push((
            "guidance",
            col().w_full().items_center().child(callout(th, &text)),
        ));
    }
    blocks.push(("primary", sections::primary(&ctx)));
    blocks.extend(sections::changing(&ctx).map(|e| ("changing", e)));
    blocks.push((
        "all-primary",
        sections::all_lines(&ctx, sections::Which::Primary),
    ));
    blocks.extend(sections::relating(&ctx).map(|e| ("relating", e)));
    blocks.push(("notes", notes::notes(&ctx)));

    let mut body = col()
        .w_full()
        .max_w(metrics::READING_MAX_W)
        .gap(metrics::SECTION_GAP)
        .child(header::header(&ctx))
        .child(figures::figures(&ctx));
    for (i, (name, b)) in blocks.into_iter().enumerate() {
        body = body.child(stagger(b.key(format!("reading/{name}")), i + 1));
    }
    let mut pane = Pane::new(key, copy::PANE_READING, body.key("reading/page"));
    pane.actions = header::actions(ui, th, !r.question.trim().is_empty(), layer);
    pane
}
