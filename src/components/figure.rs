//! A hexagram figure: six lines, top line first (DESIGN §5.3).

use super::line::{LineState, line, line_height};
use crate::copy;
use crate::theme::Theme;
use iching::{Bits, Hexagram, LineValue};
use rune::{El, col, el};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FigureRole {
    /// The cast hexagram: changing lines in accent, with markers.
    Primary,
    /// The transformed hexagram: lines that changed show accent at 55%.
    Relating,
    /// No change information (library tiles, detail view).
    Plain,
}

impl FigureRole {
    fn slug(self) -> &'static str {
        match self {
            FigureRole::Primary => "primary",
            FigureRole::Relating => "relating",
            FigureRole::Plain => "plain",
        }
    }
}

/// Six young lines from a bit pattern (bottom first), for plain figures.
pub fn lines_from_bits(bits: Bits) -> [LineValue; 6] {
    std::array::from_fn(|i| {
        if bits.line(i as u8 + 1) {
            LineValue::YoungYang
        } else {
            LineValue::YoungYin
        }
    })
}

/// Total height of a figure of this width.
pub fn figure_height(width: f32) -> f32 {
    6.0 * line_height(width) + 5.0 * gap(width)
}

fn gap(width: f32) -> f32 {
    (width * 0.075).round()
}

/// `cast` holds the six cast values, bottom first. For `Relating` the changed values are drawn.
/// `id` is the reading id or tile number, used in the key `fig/{role}/{id}`. `hex` supplies the
/// accessible name when known.
pub fn figure(
    th: &Theme,
    cast: &[LineValue; 6],
    role: FigureRole,
    width: f32,
    id: &str,
    hex: Option<&Hexagram>,
) -> El {
    let shown: [LineValue; 6] = std::array::from_fn(|i| match role {
        FigureRole::Relating => cast[i].changed(),
        _ => cast[i],
    });
    let mut stack = col().w(width).gap(gap(width)).items_center();
    // Top line (position 6) first in layout.
    for i in (0..6).rev() {
        let state = match role {
            FigureRole::Primary if cast[i].is_changing() => LineState::Changing,
            FigureRole::Relating if cast[i].is_changing() => LineState::Changed,
            _ => LineState::Plain,
        };
        stack = stack.child(line(th, shown[i], width, state).key(format!(
            "fig/{}/{id}/l{}",
            role.slug(),
            i + 1
        )));
    }
    let label = copy::figure_label(
        hex,
        &shown,
        role == FigureRole::Primary,
        role == FigureRole::Plain,
    );
    el().key(format!("fig/{}/{id}", role.slug()))
        .role("image")
        .label(label)
        .child(stack)
}
