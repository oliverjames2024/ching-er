//! One hexagram line (DESIGN §5.2).

use crate::theme::Theme;
use iching::LineValue;
use rune::{El, Transition, el, row, text};
use std::f32::consts::FRAC_PI_4;

/// How a line is inked.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LineState {
    /// Static ink (`ink`), no marker.
    Plain,
    /// Changing line in the primary figure: accent ink and a marker.
    Changing,
    /// A line that changed, in the relating figure: accent at 55%.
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
    let r = h * 0.25;
    let ink = match state {
        LineState::Plain => th.c.ink,
        LineState::Changing => th.c.accent,
        LineState::Changed => th.accent_at(0.55),
    };
    let bars = if value.is_yang() {
        row()
            .w(width)
            .h(h)
            .child(el().w_full().h(h).radius(r).fill(ink))
    } else {
        let gap = (width * 0.16).round();
        let half = (width - gap) / 2.0;
        row()
            .w(width)
            .h(h)
            .gap(gap)
            .child(el().w(half).h(h).radius(r).fill(ink))
            .child(el().w(half).h(h).radius(r).fill(ink))
    };
    let mut out = bars
        .transition(Transition::scale(0.4).combined(Transition::opacity()))
        .transition_motion(th.motion.line_draw, th.motion.quick);
    if state == LineState::Changing && value.is_changing() {
        out = out.child(marker(th, value.is_yang(), width));
    }
    out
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
                .border(1.5, th.c.hairline)
                .border_dash(4.0, 3.0)
                .opacity(0.5),
        )
        .child(
            text(n.to_string())
                .font(th.t.meta)
                .color(th.c.ink_faint)
                .absolute(-(MARKER_GAP + 8.0), (h - 14.0) / 2.0),
        )
}
