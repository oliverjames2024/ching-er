//! The reading screen (SPEC §4): header, figures, guidance, sections and notes in one column.

mod figures;
mod header;
mod notes;
mod sections;

use crate::components::callout::callout;
use crate::state::Ui;
use crate::theme::{Theme, metrics};
use iching::{Guidance, Hexagram, Reading, ReadingId};
use rune::{Cx, El, ScrollSpec, Transition, col};

/// Everything the section builders share.
pub(super) struct Ctx<'a> {
    pub ui: &'a Ui,
    pub th: &'a Theme,
    pub r: &'a Reading,
    pub primary: &'a Hexagram,
    pub relating: Option<&'a Hexagram>,
    pub guidance: Guidance,
}

/// M-stagger: fade and rise, `0.04 s` later for each block, capped at `0.24 s`.
fn stagger(el: El, index: usize) -> El {
    el.transition(Transition::opacity().combined(Transition::offset(0.0, 6.0)))
        .enter_delay((0.04 * index as f32).min(0.24))
}

pub fn view(ui: &Ui, cx: &Cx<Ui>, th: &Theme, id: &ReadingId, layer: &mut Vec<El>) -> El {
    let narrow = cx.window_size().0 < 980.0;
    let pad = if narrow {
        metrics::PAGE_PAD_X_NARROW
    } else {
        metrics::PAGE_PAD_X
    };
    let page = col().key("reading/page").grow(1.0).min_w(0.0).h_full();
    let Some(r) = ui.history.find(id) else {
        return page;
    };
    let ctx = Ctx {
        ui,
        th,
        r,
        primary: r.primary_hexagram(ui.lib),
        relating: r.relating_hexagram(ui.lib),
        guidance: r.guidance(ui.lib),
    };
    let sp = metrics::SPACE;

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
        .child(header::header(&ctx, layer))
        .child(figures::figures(&ctx));
    for (i, (name, b)) in blocks.into_iter().enumerate() {
        body = body.child(stagger(b.key(format!("reading/{name}")), i + 1));
    }
    header::confirm_delete(ui, th, layer);
    page.child(
        col()
            .w_full()
            .grow(1.0)
            .min_h(0.0)
            .items_center()
            .px(pad)
            .pt(metrics::PAGE_PAD_TOP)
            .pb(sp[9])
            .scroll(ScrollSpec {
                stick_bottom: false,
            })
            .child(body),
    )
}
