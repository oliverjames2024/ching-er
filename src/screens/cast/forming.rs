//! The forming hexagram: six numbered slots filled from the bottom, with trigram captions.

use super::machine::CastScreen;
use crate::components::line::{LineState, MARKER_GAP, empty_slot, line, line_height};
use crate::copy;
use crate::theme::{Theme, metrics};
use iching::{Bits, Library};
use rune::{El, Transition, col, el, row, text};

/// The 120 pt forming figure of DESIGN §4 (`fig_sm`).
const W: f32 = metrics::FIG_SM;

fn gap() -> f32 {
    (W * 0.075).round()
}

pub fn forming(th: &Theme, lib: &Library, c: &CastScreen) -> El {
    let h = line_height(W);
    let tosses = c.partial.tosses();
    let mut stack = col()
        .key("cast/figure")
        .w(W)
        .gap(gap())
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
                el().key(format!("cast/slot/{pos}/line"))
                    .w(W)
                    .h(h)
                    .child(line(th, t.value, W, state))
                    .child(number)
            }
            None => el()
                .key(format!("cast/slot/{pos}/empty"))
                .w(W)
                .h(h)
                .child(empty_slot(th, pos as u8, W)),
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
        let (u, l) = (lib.trigram(hex.upper), lib.trigram(hex.lower));
        Some(vec![
            (u.symbol.clone(), true),
            (format!("{} over", u.image), false),
            (l.symbol.clone(), true),
            (l.image.clone(), false),
        ])
    } else if n >= 3 {
        let lower = bits_of(c).0 & 0b111;
        lib.trigrams_in_matrix_order()
            .iter()
            .map(|id| lib.trigram(*id))
            .find(|t| t.bits.0 == lower)
            .map(|t| {
                vec![
                    ("Lower:".to_string(), false),
                    (t.symbol.clone(), true),
                    (t.image.clone(), false),
                ]
            })
    } else {
        None
    };
    let slot = row().h(28.0).items_center();
    match label {
        Some(parts) => {
            let mut r = row()
                .key(format!("cast/caption/{}", n >= 6))
                .items_center()
                .gap(metrics::SPACE[2])
                .transition(Transition::opacity())
                .transition_motion(th.motion.smooth, th.motion.quick);
            for (s, symbol) in parts {
                let style = if symbol { th.t.symbol } else { th.t.meta };
                r = r.child(text(s).font(style).color(th.c.ink_muted));
            }
            slot.child(r)
        }
        None => slot,
    }
}
