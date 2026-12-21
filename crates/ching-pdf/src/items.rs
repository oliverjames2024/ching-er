//! What is drawn on a page: text runs and a few vector shapes, in points from the page's top
//! left. Layout produces these; `draw` turns them into PDF operators.

use crate::fonts::Face;
use crate::palette::Rgb;

#[derive(Clone, Debug, PartialEq)]
pub enum Item {
    /// A single line of text; `y` is the baseline.
    Text {
        x: f32,
        y: f32,
        face: Face,
        size: f32,
        color: Rgb,
        text: String,
    },
    /// A filled rounded rectangle (the bars of a figure, hairlines).
    Round {
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        r: f32,
        color: Rgb,
    },
    /// A circle outline of centre-line radius `r`.
    Ring {
        cx: f32,
        cy: f32,
        r: f32,
        width: f32,
        color: Rgb,
    },
    /// An open polyline with round caps and joins.
    Stroke {
        pts: Vec<(f32, f32)>,
        width: f32,
        color: Rgb,
    },
}

impl Item {
    pub fn shifted(&self, dx: f32, dy: f32) -> Item {
        let mut it = self.clone();
        match &mut it {
            Item::Text { x, y, .. } | Item::Round { x, y, .. } => {
                *x += dx;
                *y += dy;
            }
            Item::Ring { cx, cy, .. } => {
                *cx += dx;
                *cy += dy;
            }
            Item::Stroke { pts, .. } => {
                for p in pts {
                    p.0 += dx;
                    p.1 += dy;
                }
            }
        }
        it
    }
}

/// A piece of the flow that is never split across pages. Item positions are relative to the
/// chunk's top-left corner of the page (x is already absolute).
#[derive(Clone, Debug, Default)]
pub struct Chunk {
    pub items: Vec<Item>,
    pub height: f32,
    /// Space above it, dropped at the top of a page.
    pub before: f32,
    /// Stay on the same page as the chunk after this one.
    pub keep_next: bool,
    /// Not drawn at the top of a page (a rule between passages), nor the space after it.
    pub skip_at_top: bool,
}

/// A laid-out page.
#[derive(Clone, Debug, Default)]
pub struct Page {
    pub items: Vec<Item>,
}
