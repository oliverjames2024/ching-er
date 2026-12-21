//! The text sections (SPEC §4): primary, changing lines, the "all six lines" accordions and the
//! relating hexagram. Each is one grouped card under a sentence-case label.

use super::Ctx;
use crate::components::section::{RowFlags, group, line_row, section, stack, text_row, use_of_row};
use crate::copy;
use crate::state::Ui;
use crate::theme::metrics;
use iching::{Bits, Guidance, Hexagram, LineValue, labels};
use rune::{El, col, row, text};
use rune_kit::{Collapsible, ControlSize};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Which {
    Primary,
    Relating,
}

fn lead_line_primary(g: Guidance, pos: u8) -> bool {
    match g {
        Guidance::OneLine { line } => line == pos,
        Guidance::TwoLines { upper, .. } => upper == pos,
        _ => false,
    }
}

fn lead_line_relating(g: Guidance, pos: u8) -> bool {
    match g {
        Guidance::RelatingStaticLines { lower, .. } => lower == pos,
        Guidance::RelatingStaticLine { line } => line == pos,
        _ => false,
    }
}

fn young(yang: bool) -> LineValue {
    if yang {
        LineValue::YoungYang
    } else {
        LineValue::YoungYin
    }
}

/// "Primary · 3 Zhūn": Judgment and Image.
pub fn primary(ctx: &Ctx) -> El {
    let (th, h) = (ctx.th, ctx.primary);
    let leads = matches!(
        ctx.guidance,
        Guidance::PrimaryJudgment | Guidance::BothJudgments
    );
    section(
        th,
        &copy::primary_heading(h.number, &h.pinyin),
        vec![
            text_row(th, copy::JUDGMENT, &h.judgment, leads),
            text_row(th, copy::IMAGE, &h.image, false),
        ],
    )
}

/// "Changing lines", bottom to top, plus the use-of row when all six change on 1 or 2.
pub fn changing(ctx: &Ctx) -> Option<El> {
    let (th, r, h) = (ctx.th, ctx.r, ctx.primary);
    let positions = r.changing_lines();
    if positions.is_empty() {
        return None;
    }
    let mut rows: Vec<El> = positions
        .iter()
        .map(|&p| {
            let t = r.tosses[p as usize - 1].value;
            line_row(
                th,
                t,
                &labels::line_label(t.is_yang(), p),
                &h.lines[p as usize - 1],
                RowFlags {
                    changing: true,
                    leads: lead_line_primary(ctx.guidance, p),
                    ..Default::default()
                },
            )
        })
        .collect();
    if let (Guidance::UseOf { hexagram }, Some(use_of)) = (ctx.guidance, &h.use_of) {
        rows.push(use_of_row(th, &copy::use_of_title(hexagram), use_of, true));
    }
    Some(section(th, copy::changing_lines_heading(), rows))
}

/// One line row of an "all six lines" list: the hexagram's own line, top line first.
fn all_row(ctx: &Ctx, which: Which, hex: &Hexagram, bits: Bits, pos: u8) -> El {
    let r = ctx.r;
    let cast = r.tosses[pos as usize - 1].value;
    let (value, flags) = match which {
        Which::Primary => (
            cast,
            RowFlags {
                changing: cast.is_changing(),
                leads: lead_line_primary(ctx.guidance, pos),
                ..Default::default()
            },
        ),
        Which::Relating => (
            young(bits.line(pos)),
            RowFlags {
                changed: cast.is_changing(),
                leads: lead_line_relating(ctx.guidance, pos),
                ..Default::default()
            },
        ),
    };
    line_row(
        ctx.th,
        value,
        &labels::line_label(bits.line(pos), pos),
        &hex.lines[pos as usize - 1],
        flags,
    )
}

/// "All six lines of {pinyin}": a collapsed kit `Collapsible` in a card, top line first.
pub fn all_lines(ctx: &Ctx, which: Which) -> El {
    let th = ctx.th;
    let (hex, bits, idx) = match which {
        Which::Primary => (ctx.primary, ctx.r.primary(), 0),
        Which::Relating => match (ctx.relating, ctx.r.relating()) {
            (Some(h), Some(b)) => (h, b, 1),
            _ => return col(),
        },
    };
    let open = ctx.ui.expanded[idx];
    let rows: Vec<El> = (1..=6u8)
        .rev()
        .map(|pos| all_row(ctx, which, hex, bits, pos))
        .collect();
    let label = copy::all_six_lines(&hex.pinyin);
    let (title, th_style, ink) = (label.clone(), th.t.ui_strong, th.c.ink);
    let (head, body) = Collapsible::new(label.clone(), open)
        .key(format!("reading/all/{idx}"))
        .arrow_always()
        .arrow_end()
        .control_size(ControlSize::ExtraLarge)
        .title_with(move |_, _| text(title).font(th_style).color(ink))
        .a11y_label(label)
        .child(stack(th, rows))
        .on_toggle(move |s: &mut Ui| s.expanded[idx] = !s.expanded[idx])
        .build_parts(&th.kit);
    let mut card = vec![row().w_full().px(metrics::SPACE[5]).child(head)];
    card.extend(body);
    group(th, card)
}

/// "Relating · 58 Duì": Judgment, Image, any unchanging lines the guidance names (four or five
/// changing), and the relating hexagram's own accordion.
pub fn relating(ctx: &Ctx) -> Option<El> {
    let (th, rel, bits) = (ctx.th, ctx.relating?, ctx.r.relating()?);
    let leads = matches!(
        ctx.guidance,
        Guidance::BothJudgments | Guidance::RelatingJudgment
    );
    let mut rows = vec![
        text_row(th, copy::JUDGMENT, &rel.judgment, leads),
        text_row(th, copy::IMAGE, &rel.image, false),
    ];
    let statics: Vec<u8> = match ctx.guidance {
        Guidance::RelatingStaticLines { lower, upper } => vec![lower, upper],
        Guidance::RelatingStaticLine { line } => vec![line],
        _ => Vec::new(),
    };
    for p in statics {
        let yang = bits.line(p);
        rows.push(line_row(
            th,
            young(yang),
            &copy::unchanging_in(&labels::line_label(yang, p), &rel.pinyin),
            &rel.lines[p as usize - 1],
            RowFlags {
                leads: lead_line_relating(ctx.guidance, p),
                ..Default::default()
            },
        ));
    }
    Some(
        col()
            .w_full()
            .gap(metrics::SECTION_GAP)
            .child(section(
                th,
                &copy::relating_heading(rel.number, &rel.pinyin),
                rows,
            ))
            .child(all_lines(ctx, Which::Relating)),
    )
}
