//! One hexagram line (DESIGN §5.2).

use crate::theme::Theme;
use iching::LineValue;
use rune::{Color, El, Transition, el, row, text};
use std::f32::consts::FRAC_PI_4;

/// How a line is inked.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LineState {
    /// Static ink (`ink`), no marker.
    Plain,
    /// Changing line in the primary figure: accent ink and a marker.
    Changing,
    /// A line that changed, in the relating figure: `accent_changed`.
    Changed,
}

/// Line height for a given width: `width * 0.09` rounded, at least 4.
pub fn line_height(width: f32) -> f32 {
    (width * 0.09).round().max(4.0)
}

/// Marker size next to a line of this width.
pub fn marker_size(width: f32) -> f32 {
    line_height(width) * 1.6
}

/// Distance between the line's right edge and its marker.
pub const MARKER_GAP: f32 = 10.0;

pub fn line(th: &Theme, value: LineValue, width: f32, state: LineState) -> El {
    let h = line_height(width);
    let ink = match state {
        LineState::Plain => th.c.ink,
        LineState::Changing => th.c.accent,
        LineState::Changed => th.c.accent_changed,
    };
    let bars = bar(value.is_yang(), width, h, (width * 0.16).round(), ink);
    let mut out = bars
        .transition(Transition::scale(0.4).combined(Transition::opacity()))
        .transition_motion(th.motion.line_draw, th.motion.quick);
    if state == LineState::Changing && value.is_changing() {
        out = out.child(marker(th, value.is_yang(), width));
    }
    out
}

/// One yang bar or a pair of yin bars: the primitive under lines, figures and small glyphs.
pub fn bar(yang: bool, width: f32, h: f32, yin_gap: f32, ink: Color) -> El {
    let r = h * 0.25;
    if yang {
        row()
            .w(width)
            .h(h)
            .child(el().w_full().h(h).radius(r).fill(ink))
    } else {
        let half = (width - yin_gap) / 2.0;
        row()
            .w(width)
            .h(h)
            .gap(yin_gap)
            .child(el().w(half).h(h).radius(r).fill(ink))
            .child(el().w(half).h(h).radius(r).fill(ink))
    }
}

/// ○ for old yang, × for old yin, hung to the right of the line.
fn marker(th: &Theme, old_yang: bool, width: f32) -> El {
    let h = line_height(width);
    let m = marker_size(width);
    let stroke = 2.0;
    let slot = el()
        .size(m, m)
        .absolute(width + MARKER_GAP, (h - m) / 2.0)
        .transition(Transition::scale(0.4).combined(Transition::opacity()))
        .transition_motion(th.motion.bouncy, th.motion.quick)
        .enter_delay(0.18);
    if old_yang {
        slot.child(el().size(m, m).radius(m / 2.0).border(stroke, th.c.accent))
    } else {
        let bar = |angle: f32| {
            el().w(m)
                .h(stroke)
                .radius(stroke / 2.0)
                .fill(th.c.accent)
                .absolute(0.0, (m - stroke) / 2.0)
                .rotate(angle)
        };
        slot.child(bar(FRAC_PI_4)).child(bar(-FRAC_PI_4))
    }
}

/// An unfilled slot in the forming figure: a dashed yang-bar outline and its number.
pub fn empty_slot(th: &Theme, n: u8, width: f32) -> El {
    let h = line_height(width);
    row()
        .w(width)
        .h(h)
        .child(
            el().w_full()
                .h(h)
                .radius(h * 0.25)
                .fill(th.c.ink_faint.alpha(0.16)),
        )
        .child(
            text(n.to_string())
                .font(th.t.meta)
                .color(th.c.ink_faint)
                .absolute(-(MARKER_GAP + 8.0), (h - 14.0) / 2.0),
        )
}
