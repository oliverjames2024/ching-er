//! The text sections, in the order of the reading screen and the Markdown export: the primary
//! hexagram, its changing lines, the relating hexagram, and the notes.

use super::Ctx;
use super::passages::{Label, Passage, divide, passage, section_heading};
use crate::flow::{Setting, Style, set_lines};
use crate::fonts::Face;
use crate::items::Chunk;
use crate::palette::{INK, INK_MUTED};
use crate::text::{paragraphs, smarten};
use iching::{Guidance, Hexagram, LineValue, labels};

const NOTES: Style = Style::new(Face::Regular, 10.5, 16.5, INK);
const CREDIT: Style = Style::new(Face::Regular, 8.0, 12.0, INK_MUTED);

fn text_label(text: &str, leads: bool) -> Label {
    Label::Text {
        text: text.into(),
        leads,
    }
}

fn young(yang: bool) -> LineValue {
    if yang {
        LineValue::YoungYang
    } else {
        LineValue::YoungYin
    }
}

/// The line the guidance says leads, in the primary hexagram.
fn leads_primary(g: Guidance, pos: u8) -> bool {
    match g {
        Guidance::OneLine { line } => line == pos,
        Guidance::TwoLines { upper, .. } => upper == pos,
        _ => false,
    }
}

/// The line the guidance says leads, in the relating hexagram.
fn leads_relating(g: Guidance, pos: u8) -> bool {
    match g {
        Guidance::RelatingStaticLines { lower, .. } => lower == pos,
        Guidance::RelatingStaticLine { line } => line == pos,
        _ => false,
    }
}

/// Judgment and Image of one hexagram (the Image's commentary is left out, as in the Markdown
/// export).
fn judgment_and_image(cx: &mut Ctx, h: &Hexagram, judgment_leads: bool) {
    let (t, c) = (h.text(cx.tr), &h.commentary);
    let with = cx.tr.has_commentary();
    passage(
        cx,
        &Passage {
            label: text_label(labels::JUDGMENT, judgment_leads),
            verse: &t.judgment,
            commentary: with.then_some(c.judgment.as_str()),
        },
    );
    divide(cx);
    passage(
        cx,
        &Passage {
            label: text_label(labels::IMAGE, false),
            verse: &t.image,
            commentary: None,
        },
    );
}

pub fn build(cx: &mut Ctx) {
    let r = cx.reading;
    let lib = cx.lib;
    let guidance = r.guidance(lib);
    let primary = r.primary_hexagram(lib);
    let changing = r.changing_lines();
    let with = cx.tr.has_commentary();

    section_heading(
        cx,
        &labels::primary_heading(primary.number, &primary.english),
    );
    let leads = matches!(
        guidance,
        Guidance::PrimaryJudgment | Guidance::BothJudgments
    );
    judgment_and_image(cx, primary, leads);

    if !changing.is_empty() {
        section_heading(cx, labels::changing_heading(changing.len()));
        let t = primary.text(cx.tr);
        for (i, &p) in changing.iter().enumerate() {
            if i > 0 {
                divide(cx);
            }
            let value = r.tosses[p as usize - 1].value;
            passage(
                cx,
                &Passage {
                    label: Label::Line {
                        text: labels::line_label(value.is_yang(), p),
                        value,
                        changing: true,
                        leads: leads_primary(guidance, p),
                    },
                    verse: &t.lines[p as usize - 1],
                    commentary: with.then_some(primary.commentary.lines[p as usize - 1].as_str()),
                },
            );
        }
        if let (Guidance::UseOf { hexagram }, Some(use_of)) = (guidance, &t.use_of) {
            divide(cx);
            passage(
                cx,
                &Passage {
                    label: text_label(&labels::use_of_title(hexagram), false),
                    verse: use_of,
                    commentary: primary.commentary.use_of.as_deref().filter(|_| with),
                },
            );
        }
    }

    if let (Some(rel), Some(rel_bits)) = (r.relating_hexagram(lib), r.relating()) {
        section_heading(cx, &labels::relating_heading(rel.number, &rel.english));
        let leads = matches!(
            guidance,
            Guidance::BothJudgments | Guidance::RelatingJudgment
        );
        judgment_and_image(cx, rel, leads);
        let statics: Vec<u8> = match guidance {
            Guidance::RelatingStaticLines { lower, upper } => vec![lower, upper],
            Guidance::RelatingStaticLine { line } => vec![line],
            _ => Vec::new(),
        };
        if !statics.is_empty() {
            section_heading(cx, &labels::unchanging_heading(rel.number, &rel.english));
            let t = rel.text(cx.tr);
            for (i, &p) in statics.iter().enumerate() {
                if i > 0 {
                    divide(cx);
                }
                let yang = rel_bits.line(p);
                passage(
                    cx,
                    &Passage {
                        label: Label::Line {
                            text: labels::line_label(yang, p),
                            value: young(yang),
                            changing: false,
                            leads: leads_relating(guidance, p),
                        },
                        verse: &t.lines[p as usize - 1],
                        commentary: with.then_some(rel.commentary.lines[p as usize - 1].as_str()),
                    },
                );
            }
        }
    }

    notes(cx);
    credit(cx);
}

fn notes(cx: &mut Ctx) {
    let text = smarten(&cx.fonts.printable(Face::Regular, cx.reading.notes.trim()));
    if text.is_empty() {
        return;
    }
    section_heading(cx, labels::NOTES_LABEL);
    let set = Setting::left(cx.geom.text_x, cx.geom.text_w);
    let mut groups = Vec::new();
    for (i, para) in paragraphs(&text).into_iter().enumerate() {
        let mut lines = Vec::new();
        for (j, row) in para.split('\n').enumerate() {
            let mut part = set_lines(cx.fonts, &NOTES, set, row);
            if j == 0 && i > 0 {
                part[0].before = 9.0;
            }
            lines.extend(part);
        }
        groups.push(lines);
    }
    cx.flow.lines(groups, None, false);
}

/// The source credit closes the last page.
fn credit(cx: &mut Ctx) {
    let g = cx.geom;
    cx.flow.space(40.0);
    let set = Setting::left(g.left, g.content_w);
    let lines = set_lines(cx.fonts, &CREDIT, set, cx.tr.plain_credit());
    let h: f32 = lines.iter().map(|l| l.height).sum();
    let mut items = Vec::new();
    for l in &lines {
        items.extend(l.items.clone());
    }
    cx.flow.push(Chunk {
        items,
        height: h,
        ..Chunk::default()
    });
}
