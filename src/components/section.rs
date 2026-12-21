//! Section label, grouped card and its rows (DESIGN §5.4). No badges, tints or side bars.

use super::line::{LineState, line};
use crate::copy;
use crate::theme::{Theme, card, metrics};
use iching::LineValue;
use rune::{El, TextStyle, col, el, row, text};

const PAD_X: f32 = 16.0;
const PAD_Y: f32 = 14.0;
/// Width of the line glyph gutter in a line row, and of the glyph itself.
const GUTTER: f32 = 48.0;
const GLYPH_W: f32 = 26.0;

/// A sentence-case label above a card.
pub fn section_label(th: &Theme, label: &str) -> El {
    text(label)
        .font(th.t.section)
        .color(th.c.ink_muted)
        .pl(metrics::SPACE[2])
}

/// The faint divider between rows, inset from both sides.
pub fn divider(th: &Theme) -> El {
    el().w_full()
        .h(1.0)
        .px(PAD_X)
        .child(el().w_full().h(1.0).fill(th.c.divider))
}

/// Rows separated by dividers, with no card around them.
pub fn stack(th: &Theme, rows: Vec<El>) -> El {
    let mut body = col().w_full();
    for (i, r) in rows.into_iter().enumerate() {
        if i > 0 {
            body = body.child(divider(th));
        }
        body = body.child(r);
    }
    body
}

/// A card of rows separated by faint inset dividers.
pub fn group(th: &Theme, rows: Vec<El>) -> El {
    card(stack(th, rows), th)
        .w_full()
        .clip_rounded(metrics::RADIUS_LG)
}

/// A label above a card, spaced as DESIGN §5.4: 8 pt between.
pub fn section(th: &Theme, label: &str, rows: Vec<El>) -> El {
    col()
        .w_full()
        .gap(metrics::SPACE[3])
        .child(section_label(th, label))
        .child(group(th, rows))
}

/// "Leads" in the line-row style: `ink`, weight 600.
fn leads_tag(th: &Theme) -> El {
    text(copy::LEADS)
        .font(TextStyle {
            weight: 600.0,
            ..th.t.meta
        })
        .color(th.c.ink)
}

/// A Judgment / Image row: a muted label, then the serif body 4 pt below. `leads` adds the
/// "Leads" mark at the right of the label line.
pub fn text_row(th: &Theme, label: &str, body: &str, leads: bool) -> El {
    let mut head = row()
        .w_full()
        .items_center()
        .child(text(label).font(th.t.ui_strong).color(th.c.ink_muted));
    if leads {
        head = head.child(el().grow(1.0)).child(leads_tag(th));
    }
    col()
        .w_full()
        .gap(metrics::SPACE[2])
        .px(PAD_X)
        .py(PAD_Y)
        .child(head)
        .child(
            text(body)
                .font(th.t.body_serif)
                .color(th.c.ink)
                .wrap()
                .w_full(),
        )
}

/// Which words a line row carries.
#[derive(Clone, Copy, Debug, Default)]
pub struct RowFlags {
    /// Changing line: accent glyph and the word "changing".
    pub changing: bool,
    /// A line that changed, read in the relating hexagram: the glyph in softened accent.
    pub changed: bool,
    /// The line the guidance names: "Leads", and a heavier label.
    pub leads: bool,
}

/// A line row: the mini line glyph in a gutter, the label and its serif text beside it.
pub fn line_row(th: &Theme, value: LineValue, title: &str, body: &str, flags: RowFlags) -> El {
    let c = &th.c;
    let state = if flags.changing {
        LineState::Changing
    } else if flags.changed {
        LineState::Changed
    } else {
        LineState::Plain
    };
    let glyph = el()
        .w(GUTTER)
        .h(th.t.headline.line_height)
        .shrink()
        .items_center()
        .child(line(th, value, GLYPH_W, state));
    let label_style = if flags.leads {
        TextStyle {
            weight: 650.0,
            ..th.t.headline
        }
    } else {
        th.t.headline
    };
    let mut head = row()
        .w_full()
        .items_center()
        .child(text(title).font(label_style).color(c.ink))
        .child(el().grow(1.0));
    if flags.leads {
        head = head.child(leads_tag(th));
    }
    if flags.changing {
        head = head.child(
            text(copy::CHANGING_TAG)
                .font(th.t.meta)
                .color(c.accent)
                .ml(if flags.leads { metrics::SPACE[4] } else { 0.0 }),
        );
    }
    row().w_full().px(PAD_X).py(PAD_Y).child(glyph).child(
        col()
            .grow(1.0)
            .min_w(0.0)
            .gap(metrics::SPACE[3])
            .child(head)
            .child(
                text(body)
                    .font(th.t.body_serif)
                    .color(c.ink)
                    .wrap()
                    .w_full(),
            ),
    )
}

/// The use-of row (all six lines changing on hexagram 1 or 2): a title and the serif text, with
/// no line glyph.
pub fn use_of_row(th: &Theme, title: &str, body: &str, leads: bool) -> El {
    let label = TextStyle {
        weight: if leads { 650.0 } else { 600.0 },
        ..th.t.headline
    };
    let mut head = row()
        .w_full()
        .items_center()
        .child(text(title).font(label).color(th.c.ink));
    if leads {
        head = head.child(el().grow(1.0)).child(leads_tag(th));
    }
    col()
        .w_full()
        .gap(metrics::SPACE[3])
        .px(PAD_X)
        .py(PAD_Y)
        .child(head)
        .child(
            text(body)
                .font(th.t.body_serif)
                .color(th.c.ink)
                .wrap()
                .w_full(),
        )
}
