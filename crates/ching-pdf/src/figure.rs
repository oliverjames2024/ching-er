//! The hexagram figure, drawn as vector shapes with the app's proportions (DESIGN §5.2, §5.3,
//! `src/components/line.rs` and `figure.rs`), all as fractions of the figure's width.

use crate::items::Item;
use crate::palette::{ACCENT, INK, Rgb, accent_changed};
use iching::{Bits, LineValue};

/// Line height: the app's `width * 0.09`.
pub const LINE_H: f32 = 0.09;
/// Gap between lines: `width * 0.075`.
pub const GAP: f32 = 0.075;
/// The split of a broken line: `width * 0.16`.
pub const YIN_GAP: f32 = 0.16;
/// Corner radius: a quarter of the line height.
pub const RADIUS: f32 = 0.25;
/// The changing marker is 1.6 line heights across.
pub const MARKER: f32 = 1.6;
/// Marker distance from the line's end and its stroke: 10 and 2 pt at the app's 168 pt figure.
pub const MARKER_GAP: f32 = 10.0 / 168.0;
pub const MARKER_STROKE: f32 = 2.0 / 168.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    /// The cast hexagram: changing lines in accent, with markers.
    Primary,
    /// The transformed hexagram: the lines that changed in the soft accent.
    Relating,
}

pub fn line_height(w: f32) -> f32 {
    w * LINE_H
}

pub fn height(w: f32) -> f32 {
    6.0 * line_height(w) + 5.0 * w * GAP
}

/// A yang bar or a pair of yin bars with their left edge at `x` and top at `y`.
pub fn bar(yang: bool, x: f32, y: f32, w: f32, h: f32, yin_gap: f32, color: Rgb) -> Vec<Item> {
    let round = |x, w| Item::Round {
        x,
        y,
        w,
        h,
        r: h * RADIUS,
        color,
    };
    if yang {
        vec![round(x, w)]
    } else {
        let half = (w - yin_gap) / 2.0;
        vec![round(x, half), round(x + half + yin_gap, half)]
    }
}

/// The ○ (old yang) or ✕ (old yin) centred on `(cx, cy)`, `m` across.
pub fn marker(old_yang: bool, cx: f32, cy: f32, m: f32, stroke: f32, color: Rgb) -> Vec<Item> {
    if old_yang {
        vec![Item::Ring {
            cx,
            cy,
            r: m / 2.0 - stroke / 2.0,
            width: stroke,
            color,
        }]
    } else {
        // Two bars of length `m` crossed at 45 degrees reach m / (2 sqrt 2) either way.
        let d = m / 2.0 * std::f32::consts::FRAC_1_SQRT_2;
        vec![
            Item::Stroke {
                pts: vec![(cx - d, cy - d), (cx + d, cy + d)],
                width: stroke,
                color,
            },
            Item::Stroke {
                pts: vec![(cx - d, cy + d), (cx + d, cy - d)],
                width: stroke,
                color,
            },
        ]
    }
}

/// A figure of width `w` with its top-left corner at `(x, y)`. `cast` is the six cast values,
/// bottom first; for [`Role::Relating`] the changed values are drawn.
pub fn figure(cast: &[LineValue; 6], role: Role, x: f32, y: f32, w: f32) -> Vec<Item> {
    let (h, gap) = (line_height(w), w * GAP);
    let mut items = Vec::new();
    for pos in (0..6).rev() {
        let value = match role {
            Role::Primary => cast[pos],
            Role::Relating => cast[pos].changed(),
        };
        let top = y + (5 - pos) as f32 * (h + gap);
        let color = match (role, cast[pos].is_changing()) {
            (Role::Primary, true) => ACCENT,
            (Role::Relating, true) => accent_changed(),
            _ => INK,
        };
        items.extend(bar(value.is_yang(), x, top, w, h, w * YIN_GAP, color));
        if role == Role::Primary && cast[pos].is_changing() {
            let m = h * MARKER;
            let cx = x + w + w * MARKER_GAP + m / 2.0;
            items.extend(marker(
                value.is_yang(),
                cx,
                top + h / 2.0,
                m,
                (w * MARKER_STROKE).max(1.2),
                ACCENT,
            ));
        }
    }
    items
}

/// A trigram glyph (three bars, top line first) as in the app's captions, `w` wide.
pub fn trigram(bits: Bits, x: f32, y: f32, w: f32, color: Rgb) -> Vec<Item> {
    let (h, gap) = (w * 0.16, w * 0.15);
    let mut items = Vec::new();
    for i in 0..3 {
        let line = 3 - i as u8;
        items.extend(bar(
            bits.line(line),
            x,
            y + i as f32 * (h + gap),
            w,
            h,
            w * 0.2,
            color,
        ));
    }
    items
}

/// Height of [`trigram`].
pub fn trigram_height(w: f32) -> f32 {
    3.0 * w * 0.16 + 2.0 * w * 0.15
}

/// A single line as the small glyph beside a passage: `w` wide, with its marker when it is a
/// changing line of the primary hexagram.
pub fn mini_line(value: LineValue, changing: bool, x: f32, y: f32, w: f32) -> Vec<Item> {
    let h = w * 0.14;
    let color = if changing { ACCENT } else { INK };
    let mut items = bar(value.is_yang(), x, y, w, h, w * YIN_GAP, color);
    if changing && value.is_changing() {
        let m = 7.0;
        items.extend(marker(
            value.is_yang(),
            x + w + 8.0 + m / 2.0,
            y + h / 2.0,
            m,
            1.1,
            ACCENT,
        ));
    }
    items
}
