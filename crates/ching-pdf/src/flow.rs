//! Building the flow: lines of text become chunks that the paginator places. Chunks carry the
//! rules that keep a heading with its text and avoid single stranded lines (widows, orphans).

use crate::fonts::{ASCENT, DESCENT, Face, Fonts};
use crate::items::{Chunk, Item};
use crate::palette::Rgb;
use crate::text::{Line, wrap, wrap_balanced};

/// A paragraph of this many lines or fewer is never split across pages.
const KEEP_WHOLE: usize = 6;

#[derive(Clone, Copy, Debug)]
pub struct Style {
    pub face: Face,
    pub size: f32,
    /// Line height.
    pub lh: f32,
    pub color: Rgb,
}

impl Style {
    pub const fn new(face: Face, size: f32, lh: f32, color: Rgb) -> Style {
        Style {
            face,
            size,
            lh,
            color,
        }
    }

    /// Baseline of a line of this style, from the top of its line box.
    pub fn baseline(&self) -> f32 {
        (self.lh - (ASCENT + DESCENT) * self.size) / 2.0 + ASCENT * self.size
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Align {
    Left,
    Center,
}

/// One line of a paragraph: its items relative to the line's top-left, and its height.
#[derive(Clone, Debug)]
pub struct LineSpec {
    pub items: Vec<Item>,
    pub height: f32,
    pub before: f32,
}

/// A text item for `line` at `x`, placed in a line box of `st.lh`.
pub fn text_item(st: &Style, x: f32, y_top: f32, text: &str) -> Item {
    Item::Text {
        x,
        y: y_top + st.baseline(),
        face: st.face,
        size: st.size,
        color: st.color,
        text: text.to_string(),
    }
}

/// How a paragraph is set.
#[derive(Clone, Copy, Debug)]
pub struct Setting {
    pub x: f32,
    pub width: f32,
    pub align: Align,
    pub balanced: bool,
    /// Extra left indent of the second and later lines (a hanging verse line).
    pub hang: f32,
}

impl Setting {
    pub fn left(x: f32, width: f32) -> Setting {
        Setting {
            x,
            width,
            align: Align::Left,
            balanced: false,
            hang: 0.0,
        }
    }

    pub fn centred(x: f32, width: f32) -> Setting {
        Setting {
            align: Align::Center,
            balanced: true,
            ..Setting::left(x, width)
        }
    }
}

/// Wraps `text` (one paragraph) into line specs.
pub fn set_lines(fonts: &Fonts, st: &Style, set: Setting, text: &str) -> Vec<LineSpec> {
    let width = |first: bool| set.width - if first { 0.0 } else { set.hang };
    let lines: Vec<Line> = if set.balanced {
        wrap_balanced(fonts, st.face, st.size, text, width(true))
    } else if set.hang > 0.0 {
        // The first line is wider than the rest; wrap the remainder again at the hanging width.
        let first = wrap(fonts, st.face, st.size, text, width(true));
        let rest: String = first
            .iter()
            .skip(1)
            .map(|l| l.text.as_str())
            .collect::<Vec<_>>()
            .join(" ");
        let mut out: Vec<Line> = first.into_iter().take(1).collect();
        if !rest.is_empty() {
            out.extend(wrap(fonts, st.face, st.size, &rest, width(false)));
        }
        out
    } else {
        wrap(fonts, st.face, st.size, text, set.width)
    };
    lines
        .iter()
        .enumerate()
        .map(|(i, l)| {
            let indent = if i == 0 { 0.0 } else { set.hang };
            let x = match set.align {
                Align::Left => set.x + indent,
                Align::Center => set.x + (set.width - l.width) / 2.0,
            };
            LineSpec {
                items: if l.text.is_empty() {
                    Vec::new()
                } else {
                    vec![text_item(st, x, 0.0, &l.text)]
                },
                height: st.lh,
                before: 0.0,
            }
        })
        .collect()
}

/// The label beside a passage (in the label column) and how far its text is pushed down.
#[derive(Clone, Debug, Default)]
pub struct Head {
    pub items: Vec<Item>,
    pub height: f32,
    /// The body starts this far below the chunk's top, so its first baseline meets the label's.
    pub body_dy: f32,
}

#[derive(Default)]
pub struct Flow {
    pub chunks: Vec<Chunk>,
    pending: f32,
}

impl Flow {
    /// Space before the next chunk.
    pub fn space(&mut self, h: f32) {
        self.pending += h;
    }

    pub fn push(&mut self, mut c: Chunk) {
        c.before += self.pending;
        self.pending = 0.0;
        self.chunks.push(c);
    }

    /// A hairline across `x..x + w`, kept with what follows and left out at the top of a page.
    pub fn rule(&mut self, x: f32, w: f32, color: Rgb) {
        self.push(Chunk {
            items: vec![Item::Round {
                x,
                y: 0.0,
                w,
                h: 0.6,
                r: 0.3,
                color,
            }],
            height: 0.6,
            before: 0.0,
            keep_next: true,
            skip_at_top: true,
        });
    }

    /// Paragraphs of lines (each group is one paragraph; their `before` is the gap above its
    /// first line). The first lines carry `head`. The last chunk keeps with the next chunk when
    /// `keep_end` is set.
    pub fn lines(&mut self, groups: Vec<Vec<LineSpec>>, head: Option<Head>, keep_end: bool) {
        let head = head.unwrap_or_default();
        let ngroups = groups.len();
        for (g, lines) in groups.into_iter().enumerate() {
            let n = lines.len();
            let mut i = 0;
            while i < n {
                // The head chunk takes as many lines as the label is tall, and at least two.
                let take = if g == 0 && i == 0 {
                    let mut acc = head.body_dy;
                    let mut k = 0;
                    while k < n && (acc < head.height || k < 2.min(n)) {
                        acc += lines[k].height;
                        k += 1;
                    }
                    k.max(1)
                } else {
                    1
                };
                let first = g == 0 && i == 0;
                let mut y = if first { head.body_dy } else { 0.0 };
                let mut items = if first {
                    head.items.clone()
                } else {
                    Vec::new()
                };
                for l in &lines[i..i + take] {
                    items.extend(l.items.iter().map(|it| it.shifted(0.0, y)));
                    y += l.height;
                }
                let last = i + take - 1;
                let keep_in_para = last + 1 < n && (n <= KEEP_WHOLE || last == 0 || last == n - 2);
                let keep_end_here = last + 1 == n && g + 1 == ngroups && keep_end;
                self.push(Chunk {
                    items,
                    height: if first { y.max(head.height) } else { y },
                    before: lines[i].before,
                    keep_next: keep_in_para || keep_end_here,
                    skip_at_top: false,
                });
                i += take;
            }
        }
    }
}
