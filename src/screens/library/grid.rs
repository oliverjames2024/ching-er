//! The King Wen grid: 64 tiles that fill the width (SPEC §5). Tiles are keyed by number, so a
//! search fades the others out and the rest reflow (M-filter).

use crate::actions;
use crate::components::figure::{FigureRole, figure, lines_from_bits};
use crate::state::Ui;
use crate::theme::metrics::{self, e2};
use crate::theme::{Theme, surface::surface};
use iching::Hexagram;
use rune::{El, Transition, col, el, row, text};

/// How many tiles fit across `avail`, and the width that makes them fill it.
pub fn columns(avail: f32) -> (usize, f32) {
    let (min, gap) = (metrics::TILE_W, metrics::TILE_GAP);
    let cols = (((avail + gap) / (min + gap)).floor() as usize).max(1);
    let w = (avail - gap * (cols - 1) as f32) / cols as f32;
    (cols, w.max(min.min(avail)))
}

pub fn grid(th: &Theme, hits: &[&Hexagram], avail: f32) -> El {
    let (_, w) = columns(avail);
    let mut g = row()
        .key("library/grid")
        .role("grid")
        .w_full()
        .gap(metrics::TILE_GAP)
        .flex_wrap()
        .directional_focus();
    for h in hits {
        g = g.child(tile(th, h, w));
    }
    g
}

fn tile(th: &Theme, h: &Hexagram, w: f32) -> El {
    let c = &th.c;
    let n = h.number;
    let fig = figure(
        th,
        &lines_from_bits(h.bits),
        FigureRole::Plain,
        metrics::FIG_XS,
        &format!("tile{n}"),
        Some(h),
    );
    let face = surface(col().w(w).h(metrics::TILE_H), th)
        .radius(metrics::RADIUS_LG)
        .items_center()
        .pt(metrics::SPACE[5] - metrics::SPACE[1])
        .px(metrics::SPACE[4])
        .child(fig)
        .child(
            text(n.to_string())
                .font(th.t.meta.features("'tnum' 1"))
                .color(c.ink_faint)
                .mt(metrics::SPACE[3]),
        )
        .child(
            text(h.pinyin.clone())
                .font(th.t.ui_strong)
                .color(c.ink)
                .mt(metrics::SPACE[0])
                .truncate(),
        )
        .child(
            text(h.english.clone())
                .font(th.t.meta)
                .color(c.ink_muted)
                .wrap()
                .max_lines(2)
                .align(rune::Align::Center)
                .w_full()
                .mt(metrics::SPACE[0]),
        );
    // The lift: an e2 shadow that fades in under the face, and the 1.02 scale on the whole tile.
    let mut lift = el()
        .size(w, metrics::TILE_H)
        .absolute(0.0, 0.0)
        .radius(metrics::RADIUS_LG)
        .group_opacity(0.0, 1.0)
        .group_motion(th.motion.quick, th.motion.quick);
    for s in e2(c) {
        lift = lift.box_shadow(s);
    }
    el().key(format!("library/tile/{n}"))
        .role("button")
        .label(format!("{n}, {}, {}", h.pinyin, h.english))
        .size(w, metrics::TILE_H)
        .focusable(true)
        .focus_ring_radius(metrics::RADIUS_LG)
        .hover_group()
        .hover_scale(1.02)
        .hover_motion(th.motion.quick, th.motion.quick)
        .motion(th.motion.smooth)
        .transition(Transition::opacity().combined(Transition::scale(0.96)))
        .transition_motion(th.motion.smooth, th.motion.route_exit)
        .on_press(move |ui: &mut Ui| actions::open_hexagram(ui, n))
        .child(lift)
        .child(face)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tiles_fill_the_width() {
        let (cols, w) = columns(776.0);
        assert_eq!(cols, 5);
        let used = cols as f32 * w + (cols - 1) as f32 * metrics::TILE_GAP;
        assert!((used - 776.0).abs() < 0.01);
        assert!(w >= metrics::TILE_W);
        assert_eq!(columns(100.0).0, 1);
    }
}
