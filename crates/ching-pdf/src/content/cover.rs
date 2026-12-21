//! The opening of the document: the question, the meta line, the two hexagrams and the
//! traditional emphasis.

use super::Ctx;
use crate::figure::{self, Role};
use crate::flow::{Setting, Style, set_lines, text_item};
use crate::fonts::Face;
use crate::items::{Chunk, Item};
use crate::palette::{ACCENT, INK, INK_MUTED};
use crate::text::{paragraphs, smarten};
use iching::labels::{self, Civil};
use iching::{Hexagram, Library};

const KICKER: Style = Style::new(Face::Semibold, 9.0, 13.0, INK_MUTED);
const QUESTION: Style = Style::new(Face::Semibold, 25.0, 31.0, INK);
const QUESTION_EMPTY: Style = Style::new(Face::Semibold, 25.0, 31.0, INK_MUTED);
const QUESTION_BODY: Style = Style::new(Face::Regular, 11.0, 17.5, INK);
const META: Style = Style::new(Face::Regular, 9.5, 14.0, INK_MUTED);
const NUMBER: Style = Style::new(Face::Semibold, 9.0, 12.0, INK_MUTED);
const NAME: Style = Style::new(Face::Semibold, 17.0, 22.0, INK);
const PINYIN: Style = Style::new(Face::Regular, 9.5, 14.0, INK_MUTED);
const CAPTION: Style = Style::new(Face::Regular, 9.0, 13.0, INK_MUTED);
const EMPHASIS_LABEL: Style = Style::new(Face::Regular, 8.5, 12.0, INK_MUTED);
const EMPHASIS: Style = Style::new(Face::Italic, 12.5, 19.5, INK);

/// A question longer than this, or with a line break, is body text rather than a title.
const LONG_QUESTION: usize = 80;
/// The width of one figure and the distance between the two figures' centres.
pub const FIGURE_W: f32 = 168.0;
const FIGURE_SPREAD: f32 = 296.0;
const CAPTION_W: f32 = 210.0;

pub fn is_long(question: &str) -> bool {
    question.contains('\n') || question.chars().count() > LONG_QUESTION
}

pub fn build(cx: &mut Ctx) {
    let g = cx.geom;
    let fonts = cx.fonts;
    // The kicker names the document, or labels a long question.
    let q = smarten(
        &cx.fonts
            .printable(Face::Regular, cx.reading.question.trim()),
    );
    let long = is_long(&q);
    let kicker = if long {
        labels::YOUR_QUESTION
    } else {
        "I Ching reading"
    };
    cx.flow.push(Chunk {
        items: vec![text_item(&KICKER, g.left, 0.0, kicker)],
        height: KICKER.lh,
        keep_next: true,
        ..Chunk::default()
    });
    cx.flow.space(14.0);
    if long {
        let mut groups = Vec::new();
        for (i, para) in paragraphs(&q).into_iter().enumerate() {
            let set = Setting::left(g.left, g.content_w.min(410.0));
            let mut lines = Vec::new();
            for (j, row) in para.split('\n').enumerate() {
                let mut part = set_lines(fonts, &QUESTION_BODY, set, row);
                if j == 0 {
                    part[0].before = if i == 0 { 0.0 } else { 10.0 };
                }
                lines.extend(part);
            }
            groups.push(lines);
        }
        cx.flow.lines(groups, None, true);
    } else {
        let (st, text) = if q.is_empty() {
            (QUESTION_EMPTY, labels::UNTITLED.to_string())
        } else {
            (QUESTION, labels::quoted(&q))
        };
        let set = Setting {
            balanced: true,
            ..Setting::left(g.left, g.content_w.min(430.0))
        };
        cx.flow
            .lines(vec![set_lines(fonts, &st, set, &text)], None, true);
    }
    cx.flow.space(10.0);
    let civil = Civil::from_ms(cx.reading.created_at_ms, cx.offset);
    let meta = labels::reading_meta(&civil, cx.reading.method);
    cx.flow.push(Chunk {
        items: vec![text_item(&META, g.left, 0.0, &meta)],
        height: META.lh,
        keep_next: true,
        ..Chunk::default()
    });
    cx.flow.space(46.0);
    hero(cx);
    emphasis(cx);
}

/// A caption column centred on `cx`: number, English name, pinyin and the trigram line.
fn caption(cx: &Ctx, hex: &Hexagram, centre: f32, top: f32) -> (Vec<Item>, f32) {
    let fonts = cx.fonts;
    let mut items = Vec::new();
    let mut y = top;
    let mid = |st: &Style, s: &str, y: f32| {
        let w = fonts.width(st.face, st.size, s);
        text_item(st, centre - w / 2.0, y, s)
    };
    items.push(mid(&NUMBER, &hex.number.to_string(), y));
    y += NUMBER.lh + 4.0;
    let set = Setting::centred(centre - CAPTION_W / 2.0, CAPTION_W);
    for l in set_lines(fonts, &NAME, set, &hex.english) {
        items.extend(l.items.iter().map(|i| i.shifted(0.0, y)));
        y += NAME.lh;
    }
    y += 2.0;
    items.push(mid(&PINYIN, &hex.pinyin, y));
    y += PINYIN.lh + 9.0;
    items.extend(trigram_line(cx.fonts, cx.lib, hex, centre, y));
    y += CAPTION.lh + 2.0;
    (items, y - top)
}

/// "[glyph] Thunder over [glyph] Fire", centred on `centre`, its top at `top`.
fn trigram_line(
    fonts: &crate::fonts::Fonts,
    lib: &Library,
    hex: &Hexagram,
    centre: f32,
    top: f32,
) -> Vec<Item> {
    let (upper, lower) = (lib.trigram(hex.upper), lib.trigram(hex.lower));
    let glyph_w = 10.0;
    let gap = 4.0;
    let parts = [
        (upper, format!("{} over", upper.image)),
        (lower, lower.image.clone()),
    ];
    let widths: Vec<f32> = parts
        .iter()
        .map(|(_, s)| glyph_w + gap + fonts.width(CAPTION.face, CAPTION.size, s))
        .collect();
    let between = 8.0;
    let total: f32 = widths.iter().sum::<f32>() + between;
    let mut x = centre - total / 2.0;
    let mut items = Vec::new();
    let gh = figure::trigram_height(glyph_w);
    for ((t, label), w) in parts.iter().zip(&widths) {
        items.extend(figure::trigram(
            t.bits,
            x,
            top + (CAPTION.lh - gh) / 2.0,
            glyph_w,
            INK_MUTED,
        ));
        items.push(text_item(&CAPTION, x + glyph_w + gap, top, label));
        x += w + between;
    }
    items
}

fn hero(cx: &mut Ctx) {
    let g = cx.geom;
    let r = cx.reading;
    let values = r.tosses.map(|t| t.value);
    let mid = g.left + g.content_w / 2.0;
    let fig_h = figure::height(FIGURE_W);
    let cap_top = fig_h + 28.0;
    let primary = r.primary_hexagram(cx.lib);
    let mut items = Vec::new();
    let caption_h = match r.relating_hexagram(cx.lib) {
        Some(rel) => {
            let (c1, c2) = (mid - FIGURE_SPREAD / 2.0, mid + FIGURE_SPREAD / 2.0);
            items.extend(figure::figure(
                &values,
                Role::Primary,
                c1 - FIGURE_W / 2.0,
                0.0,
                FIGURE_W,
            ));
            items.extend(figure::figure(
                &values,
                Role::Relating,
                c2 - FIGURE_W / 2.0,
                0.0,
                FIGURE_W,
            ));
            items.extend(arrow(mid, fig_h / 2.0));
            let (a, ha) = caption(cx, primary, c1, cap_top);
            let (b, hb) = caption(cx, rel, c2, cap_top);
            items.extend(a);
            items.extend(b);
            ha.max(hb)
        }
        None => {
            items.extend(figure::figure(
                &values,
                Role::Primary,
                mid - FIGURE_W / 2.0,
                0.0,
                FIGURE_W,
            ));
            let (a, ha) = caption(cx, primary, mid, cap_top);
            items.extend(a);
            ha
        }
    };

    cx.flow.push(Chunk {
        items,
        height: cap_top + caption_h,
        keep_next: false,
        ..Chunk::default()
    });
}

/// A thin arrow in the accent, pointing right, centred on `(cx, cy)`.
fn arrow(cx: f32, cy: f32) -> Vec<Item> {
    let half = 13.0;
    vec![
        Item::Stroke {
            pts: vec![(cx - half, cy), (cx + half, cy)],
            width: 1.3,
            color: ACCENT,
        },
        Item::Stroke {
            pts: vec![
                (cx + half - 5.5, cy - 5.0),
                (cx + half, cy),
                (cx + half - 5.5, cy + 5.0),
            ],
            width: 1.3,
            color: ACCENT,
        },
    ]
}

fn emphasis(cx: &mut Ctx) {
    let g = cx.geom;
    let r = cx.reading;
    let text = r.guidance(cx.lib).copy(cx.lib, r.primary(), r.relating());
    let w = 350.0;
    let x = g.left + (g.content_w - w) / 2.0;
    let label_w = cx.fonts.width(
        EMPHASIS_LABEL.face,
        EMPHASIS_LABEL.size,
        labels::GUIDANCE_LABEL,
    );
    cx.flow.space(44.0);
    cx.flow.push(Chunk {
        items: vec![text_item(
            &EMPHASIS_LABEL,
            g.left + (g.content_w - label_w) / 2.0,
            0.0,
            labels::GUIDANCE_LABEL,
        )],
        height: EMPHASIS_LABEL.lh,
        keep_next: true,
        ..Chunk::default()
    });
    cx.flow.space(8.0);
    let set = Setting::centred(x, w);
    let lines = set_lines(cx.fonts, &EMPHASIS, set, &text);
    cx.flow.lines(vec![lines], None, false);
}
