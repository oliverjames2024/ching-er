//! The figures: the primary hexagram, an arrow in accent, and the relating hexagram, each with
//! its caption (SPEC §4). With no changing lines there is only the primary figure.

use super::Ctx;
use crate::actions;
use crate::components::figure::{FigureRole, figure, figure_height};
use crate::components::glyph::{TRIGRAM_W, hexagram_glyph, trigram_caption};
use crate::copy;
use crate::state::Ui;
use crate::theme::{Theme, metrics};
use iching::{Hexagram, Library};
use rune::{Align, El, TextStyle, col, el, icon, row, text};
use rune_kit::glyphs;

/// The width of one figure column; wide enough for a two-line English name.
const COLUMN_W: f32 = 216.0;
/// Room for the arrow between the columns.
const ARROW_W: f32 = 56.0;

pub fn figures(ctx: &Ctx) -> El {
    let (th, r) = (ctx.th, ctx.r);
    let values = r.tosses.map(|t| t.value);
    let primary = figure(
        th,
        &values,
        FigureRole::Primary,
        metrics::FIG_MD,
        &r.id.0,
        Some(ctx.primary),
    )
    .matched("cast-figure")
    .matched_motion(th.motion.matched);
    let primary = column(ctx, ctx.primary, primary);
    let mut line = row().key("reading/figures").w_full().justify_center();
    match ctx.relating {
        Some(rel) => {
            let relating = figure(
                th,
                &values,
                FigureRole::Relating,
                metrics::FIG_MD,
                &r.id.0,
                Some(rel),
            );
            line = line
                .child(primary)
                .child(arrow(th))
                .child(column(ctx, rel, relating));
        }
        None => {
            line = line.child(
                col()
                    .items_center()
                    .gap(metrics::SPACE[5])
                    .child(primary)
                    .child(text(copy::NO_CHANGING).font(th.t.ui).color(th.c.ink_muted)),
            );
        }
    }
    line
}

/// Clicking a figure opens that hexagram's page.
fn open_on_press(fig: El, n: u8) -> El {
    el().key(format!("reading/open/{n}"))
        .role("button")
        .label(copy::open_hexagram(n))
        .focusable(true)
        .focus_ring_radius(metrics::RADIUS_MD)
        .on_press(move |ui: &mut Ui| actions::open_hexagram(ui, n))
        .child(fig)
}

/// ⟶ in accent, centred on the height of the figures.
fn arrow(th: &Theme) -> El {
    col()
        .w(ARROW_W)
        .h(figure_height(metrics::FIG_MD))
        .items_center()
        .justify_center()
        .child(icon(&glyphs::ARROW_RIGHT, 20.0).color(th.c.accent))
}

/// A figure with its caption: "䷂ 3 · Zhūn", the English name, and the trigram line.
fn column(ctx: &Ctx, hex: &Hexagram, fig: El) -> El {
    let th = ctx.th;
    let lib: &Library = ctx.ui.lib;
    let centred = |s: String, font: TextStyle, color| {
        text(s)
            .font(font)
            .color(color)
            .wrap()
            .w_full()
            .align(Align::Center)
    };
    col()
        .w(COLUMN_W)
        .items_center()
        .child(open_on_press(fig, hex.number))
        .child(
            row()
                .items_center()
                .gap(metrics::SPACE[3])
                .mt(metrics::SPACE[6])
                .child(hexagram_glyph(hex.bits, 18.0, th.c.ink))
                .child(
                    text(hex.number.to_string())
                        .font(th.t.ui_strong)
                        .color(th.c.ink_muted),
                ),
        )
        .child(el().h(metrics::SPACE[2]))
        .child(centred(hex.english.clone(), th.t.title, th.c.ink))
        .child(centred(hex.pinyin.clone(), th.t.meta, th.c.ink_faint))
        .child(el().h(metrics::SPACE[2]))
        .child(trigram_caption(th, lib, hex, th.t.meta, TRIGRAM_W))
}
