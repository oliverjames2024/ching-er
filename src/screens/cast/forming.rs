//! The forming hexagram: six numbered slots filled from the bottom, with trigram captions.

use super::machine::CastScreen;
use crate::components::glyph::{TRIGRAM_W, lower_caption, trigram_caption};
use crate::components::line::{LineState, MARKER_GAP, empty_slot, line, line_height};
use crate::copy;
use crate::theme::{Theme, metrics};
use iching::{Bits, Library};
use rune::{El, Transition, col, el, row, text};

fn gap(w: f32) -> f32 {
    (w * 0.075).round()
}

/// The forming figure at width `w` (DESIGN §4: `fig_md` down to `fig_sm`).
pub fn forming(th: &Theme, lib: &Library, c: &CastScreen, w: f32) -> El {
    let h = line_height(w);
    let tosses = c.partial.tosses();
    let mut stack = col()
        .key("cast/figure")
        .w(w)
        .gap(gap(w))
        .matched("cast-figure")
        .matched_motion(th.motion.matched)
        .role("image")
        .label(copy::forming_a11y(tosses.len()));
    for pos in (1..=6usize).rev() {
        let number = text(pos.to_string())
            .font(th.t.meta)
            .color(th.c.ink_faint)
            .a11y_hidden()
            .absolute(-(MARKER_GAP + 8.0), (h - 14.0) / 2.0);
        let cell = match tosses.get(pos - 1) {
            Some(t) => {
                let state = if t.value.is_changing() {
                    LineState::Changing
                } else {
                    LineState::Plain
                };
                // The line rises into its slot from the coins below.
                el().key(format!("cast/slot/{pos}/line"))
                    .w(w)
                    .h(h)
                    .child(line(th, t.value, w, state))
                    .child(number)
                    .transition(Transition::offset(0.0, h * 2.0).combined(Transition::opacity()))
                    .transition_motion(th.motion.line_draw, th.motion.quick)
            }
            None => el()
                .key(format!("cast/slot/{pos}/empty"))
                .w(w)
                .h(h)
                .child(empty_slot(th, pos as u8, w)),
        };
        stack = stack.child(cell);
    }
    col()
        .items_center()
        .gap(SP_CAPTION)
        .child(stack)
        .child(caption(th, lib, c))
}

const SP_CAPTION: f32 = metrics::SPACE[6];

fn bits_of(c: &CastScreen) -> Bits {
    let mut b = 0u8;
    for (i, t) in c.partial.tosses().iter().enumerate() {
        b |= (t.value.is_yang() as u8) << i;
    }
    Bits(b)
}

fn caption(th: &Theme, lib: &Library, c: &CastScreen) -> El {
    let n = c.partial.len();
    let label = if n >= 6 {
        let hex = lib.by_bits(bits_of(c));
        Some(trigram_caption(th, lib, hex, th.t.meta, TRIGRAM_W))
    } else if n >= 3 {
        let lower = bits_of(c).0 & 0b111;
        lib.trigrams_in_matrix_order()
            .iter()
            .map(|id| lib.trigram(*id))
            .find(|t| t.bits.0 == lower)
            .map(|t| lower_caption(th, t))
    } else {
        None
    };
    let slot = row().h(28.0).items_center();
    match label {
        Some(caption) => slot.child(
            caption
                .key(format!("cast/caption/{}", n >= 6))
                .transition(Transition::opacity())
                .transition_motion(th.motion.smooth, th.motion.quick),
        ),
        None => slot,
    }
}
