//! One passage: a label in the left column, the verse beside it, and Wilhelm's commentary
//! under it in a smaller, softer type.

use super::Ctx;
use crate::figure;
use crate::flow::{Head, LineSpec, Setting, Style, set_lines, text_item};
use crate::fonts::Face;
use crate::geom::LABEL_W;
use crate::palette::{ACCENT, INK, INK_FAINT, INK_MUTED, RULE};
use crate::text::{paragraphs, smarten, wrap};
use iching::{LineValue, labels};

pub const BODY: Style = Style::new(Face::Regular, 10.5, 16.5, INK);
const COMMENTARY: Style = Style::new(Face::Regular, 9.0, 14.0, INK_MUTED);
const COMMENTARY_TAG: Style = Style::new(Face::Regular, 8.0, 12.0, INK_FAINT);
const LABEL: Style = Style::new(Face::Semibold, 9.5, 13.0, INK);
const TAG: Style = Style::new(Face::Regular, 8.5, 12.0, ACCENT);
const LEADS: Style = Style::new(Face::Semibold, 8.5, 12.0, INK);
const SECTION: Style = Style::new(Face::Semibold, 9.5, 14.0, INK_MUTED);
const HANG: f32 = 10.0;
/// Space between a passage's verse and its commentary, and between commentary paragraphs.
const BEFORE_COMMENTARY: f32 = 9.0;
const BETWEEN_PARAGRAPHS: f32 = 6.5;
/// Space above and below the hairline between passages.
const AROUND_RULE: f32 = 15.0;

/// What stands in the label column.
pub enum Label {
    /// "Nine at the beginning" with a small line glyph above it.
    Line {
        text: String,
        value: LineValue,
        /// A changing line of the primary hexagram: accent, with its marker.
        changing: bool,
        leads: bool,
    },
    /// A name without a glyph: "Judgment", "All lines changing: the use of nines".
    Text { text: String, leads: bool },
}

pub struct Passage<'a> {
    pub label: Label,
    pub verse: &'a str,
    /// Wilhelm's commentary; `None` for Legge or when the passage has none.
    pub commentary: Option<&'a str>,
}

/// The section heading and its hairline.
pub fn section_heading(cx: &mut Ctx, text: &str) {
    let g = cx.geom;
    cx.flow.space(36.0);
    cx.flow.push(crate::items::Chunk {
        items: vec![
            text_item(&SECTION, g.left, 0.0, text),
            crate::items::Item::Round {
                x: g.left,
                y: SECTION.lh + 6.0,
                w: g.content_w,
                h: 0.6,
                r: 0.3,
                color: RULE,
            },
        ],
        height: SECTION.lh + 6.6,
        keep_next: true,
        ..Default::default()
    });
    cx.flow.space(AROUND_RULE);
}

/// The hairline between two passages of a section.
pub fn divide(cx: &mut Ctx) {
    let g = cx.geom;
    cx.flow.space(AROUND_RULE - 2.0);
    cx.flow.rule(g.left, g.content_w, RULE);
    cx.flow.space(AROUND_RULE);
}

fn head(cx: &Ctx, label: &Label) -> Head {
    let base = BODY.baseline();
    let fonts = cx.fonts;
    let x = cx.geom.left;
    let (text, leads, glyph) = match label {
        Label::Text { text, leads } => (text.as_str(), *leads, None),
        Label::Line {
            text,
            value,
            changing,
            leads,
        } => (text.as_str(), *leads, Some((*value, *changing))),
    };
    let mut items = Vec::new();
    let mut body_dy = 0.0;
    if let Some((value, changing)) = glyph {
        items.extend(figure::mini_line(value, changing, x, 2.0, 24.0));
        body_dy = 17.0;
    }
    let lines = wrap(fonts, LABEL.face, LABEL.size, text, LABEL_W);
    let mut y = body_dy + base;
    for l in &lines {
        items.push(crate::items::Item::Text {
            x,
            y,
            face: LABEL.face,
            size: LABEL.size,
            color: LABEL.color,
            text: l.text.clone(),
        });
        y += LABEL.lh;
    }
    let last_baseline = y - LABEL.lh;
    let mut height = last_baseline + 6.0;
    let changing = matches!(label, Label::Line { changing: true, .. });
    if changing || leads {
        let mut tx = x;
        let ty = last_baseline + 14.0;
        height = ty + 6.0;
        if changing {
            items.push(crate::items::Item::Text {
                x: tx,
                y: ty,
                face: TAG.face,
                size: TAG.size,
                color: TAG.color,
                text: labels::CHANGING_TAG.into(),
            });
            tx += fonts.width(TAG.face, TAG.size, labels::CHANGING_TAG) + 9.0;
        }
        if leads {
            items.push(crate::items::Item::Text {
                x: tx,
                y: ty,
                face: LEADS.face,
                size: LEADS.size,
                color: LEADS.color,
                text: labels::LEADS.into(),
            });
        }
    }
    Head {
        items,
        height: height.max(BODY.lh),
        body_dy,
    }
}

/// Verse lines keep their breaks; a long one wraps with a hanging indent.
fn verse_lines(cx: &Ctx, text: &str) -> Vec<LineSpec> {
    // Only verse of several lines hangs; a single run of prose (Legge) is set flush.
    let multi = text.trim().contains('\n');
    let set = Setting {
        hang: if multi { HANG } else { 0.0 },
        ..Setting::left(cx.geom.text_x, cx.geom.text_w)
    };
    text.split('\n')
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .flat_map(|l| set_lines(cx.fonts, &BODY, set, &smarten(l)))
        .collect()
}

fn commentary_groups(cx: &Ctx, text: &str) -> Vec<Vec<LineSpec>> {
    let set = Setting::left(cx.geom.text_x, cx.geom.text_w);
    paragraphs(&smarten(text))
        .into_iter()
        .enumerate()
        .map(|(i, p)| {
            let mut lines = set_lines(cx.fonts, &COMMENTARY, set, p);
            lines[0].before = if i == 0 {
                BEFORE_COMMENTARY
            } else {
                BETWEEN_PARAGRAPHS
            };
            lines
        })
        .collect()
}

pub fn passage(cx: &mut Ctx, p: &Passage) {
    let h = head(cx, &p.label);
    let commentary = p.commentary.filter(|c| !c.trim().is_empty());
    let verse = verse_lines(cx, p.verse);
    cx.flow.lines(vec![verse], Some(h), commentary.is_some());
    if let Some(c) = commentary {
        let groups = commentary_groups(cx, c);
        let tag = Head {
            items: vec![crate::items::Item::Text {
                x: cx.geom.left,
                y: COMMENTARY.baseline(),
                face: COMMENTARY_TAG.face,
                size: COMMENTARY_TAG.size,
                color: COMMENTARY_TAG.color,
                text: "Commentary".into(),
            }],
            height: COMMENTARY.lh,
            body_dy: 0.0,
        };
        cx.flow.lines(groups, Some(tag), false);
    }
}
