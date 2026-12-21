//! The trigram matrix (SPEC §5): rows are the upper trigram, columns the lower, both in
//! matrix order. Cells that miss the search dim to 20% instead of leaving.

use crate::actions;
use crate::components::figure::{FigureRole, figure, lines_from_bits};
use crate::copy;
use crate::state::Ui;
use crate::theme::{Theme, metrics, surface::surface};
use iching::search::matches_hexagram;
use iching::{Bits, Library, Trigram, TrigramId};
use rune::{El, col, el, row, text};

const HEADER_W: f32 = 112.0;
const CELL_H: f32 = 76.0;
const FIG_W: f32 = 40.0;
const GAP: f32 = 8.0;
const DIMMED: f32 = 0.2;

/// The hexagram with `upper` over `lower`.
pub fn hexagram_at(lib: &Library, upper: TrigramId, lower: TrigramId) -> u8 {
    let bits = Bits::from_trigrams(lib.trigram(lower).bits.0, lib.trigram(upper).bits.0);
    lib.by_bits(bits).number
}

pub fn matrix(ui: &Ui, th: &Theme, query: &str, avail: f32) -> El {
    let lib = ui.lib;
    let order = lib.trigrams_in_matrix_order();
    let cell_w = ((avail - HEADER_W - 8.0 * GAP) / 8.0).max(48.0);
    let mut head = row()
        .key("library/matrix/head")
        .w_full()
        .gap(GAP)
        .child(corner(th));
    for lower in order {
        head = head.child(column_header(th, lib.trigram(lower), cell_w));
    }
    let mut m = col()
        .key("library/matrix")
        .role("grid")
        .w_full()
        .gap(GAP)
        .directional_focus()
        .child(head);
    for upper in order {
        let mut r = row()
            .w_full()
            .gap(GAP)
            .items_center()
            .child(row_header(th, lib.trigram(upper)));
        for lower in order {
            r = r.child(cell(ui, th, hexagram_at(lib, upper, lower), query, cell_w));
        }
        m = m.child(r);
    }
    m
}

fn corner(th: &Theme) -> El {
    col()
        .w(HEADER_W)
        .items_start()
        .justify_end()
        .child(text(copy::LOWER_AXIS).font(th.t.meta).color(th.c.ink_faint))
        .child(text(copy::UPPER_AXIS).font(th.t.meta).color(th.c.ink_faint))
}

fn column_header(th: &Theme, t: &Trigram, w: f32) -> El {
    col()
        .key(format!("library/matrix/col/{:?}", t.id))
        .role("columnheader")
        .label(copy::trigram_header(t))
        .w(w)
        .items_center()
        .pb(metrics::SPACE[2])
        .child(text(t.symbol.clone()).font(th.t.symbol).color(th.c.ink))
        .child(text(t.image.clone()).font(th.t.ui_strong).color(th.c.ink))
        .child(text(t.pinyin.clone()).font(th.t.meta).color(th.c.ink_muted))
}

fn row_header(th: &Theme, t: &Trigram) -> El {
    row()
        .key(format!("library/matrix/row/{:?}", t.id))
        .role("rowheader")
        .label(copy::trigram_header(t))
        .w(HEADER_W)
        .items_center()
        .gap(metrics::SPACE[4])
        .child(text(t.symbol.clone()).font(th.t.symbol).color(th.c.ink))
        .child(
            col()
                .child(text(t.image.clone()).font(th.t.ui_strong).color(th.c.ink))
                .child(text(t.pinyin.clone()).font(th.t.meta).color(th.c.ink_muted)),
        )
}

fn cell(ui: &Ui, th: &Theme, n: u8, query: &str, w: f32) -> El {
    let h = ui.lib.hexagram(n);
    let hit = matches_hexagram(h, query);
    let fig = figure(
        th,
        &lines_from_bits(h.bits),
        FigureRole::Plain,
        FIG_W,
        &format!("cell{n}"),
        Some(h),
    );
    surface(el().w(w).h(CELL_H), th)
        .key(format!("library/cell/{n}"))
        .role("button")
        .label(format!("{n}, {}, {}", h.pinyin, h.english))
        .radius(metrics::RADIUS_MD)
        .focusable(true)
        .focus_ring_radius(metrics::RADIUS_MD)
        .hover_scale(1.03)
        .opacity(if hit { 1.0 } else { DIMMED })
        .opacity_motion(th.motion.smooth)
        .on_press(move |ui: &mut Ui| actions::open_hexagram(ui, n))
        .child(
            col()
                .size(w, CELL_H)
                .items_center()
                .justify_center()
                .gap(metrics::SPACE[3])
                .child(fig)
                .child(
                    text(n.to_string())
                        .font(th.t.meta.features("'tnum' 1"))
                        .color(th.c.ink_muted),
                ),
        )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matrix_places_known_hexagrams() {
        let lib = Library::bundled();
        use TrigramId::*;
        // Row Water above x column Thunder below = 3 (MILESTONES M6).
        assert_eq!(hexagram_at(lib, Kan, Zhen), 3);
        assert_eq!(hexagram_at(lib, Qian, Qian), 1);
        assert_eq!(hexagram_at(lib, Kun, Kun), 2);
        assert_eq!(hexagram_at(lib, Kun, Qian), 11); // Earth over Heaven: Peace
        assert_eq!(hexagram_at(lib, Qian, Kun), 12); // Heaven over Earth: Standstill
        assert_eq!(hexagram_at(lib, Li, Kan), 64); // Fire over Water: Before Completion
        assert_eq!(hexagram_at(lib, Kan, Li), 63);
    }

    #[test]
    fn every_cell_is_a_distinct_hexagram() {
        let lib = Library::bundled();
        let order = lib.trigrams_in_matrix_order();
        let mut seen = [false; 65];
        for u in order {
            for l in order {
                let n = hexagram_at(lib, u, l) as usize;
                assert!(!seen[n]);
                seen[n] = true;
            }
        }
    }
}
