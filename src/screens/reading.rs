//! Placeholder reading screen (M4 builds the real one): the primary figure, which the cast
//! figure flies into, and the hexagram's name.

use crate::components::figure::{FigureRole, figure};
use crate::copy;
use crate::state::Ui;
use crate::theme::{Theme, metrics};
use iching::ReadingId;
use rune::{El, col, text};

pub fn view(ui: &Ui, th: &Theme, id: &ReadingId) -> El {
    let page = col()
        .key("reading/page")
        .grow(1.0)
        .min_w(0.0)
        .h_full()
        .items_center()
        .justify_center()
        .gap(metrics::SPACE[7]);
    let Some(r) = ui.history.readings.iter().find(|r| &r.id == id) else {
        return page;
    };
    let hex = r.primary_hexagram(ui.lib);
    let values = r.tosses.map(|t| t.value);
    page.child(
        figure(
            th,
            &values,
            FigureRole::Primary,
            metrics::FIG_MD,
            &id.0,
            Some(hex),
        )
        .matched("cast-figure")
        .matched_motion(th.motion.matched),
    )
    .child(
        text(copy::reading_placeholder_title(
            hex.number,
            &hex.pinyin,
            &hex.english,
        ))
        .key("reading/title")
        .font(th.t.title)
        .color(th.c.ink),
    )
}
