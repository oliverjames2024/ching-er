//! A hexagram's page (SPEC §5): the figure and names, the text, all six lines, and the previous
//! and next hexagrams.

use super::pane::{Pane, stagger};
use crate::actions;
use crate::components::commentary::{disclosure, prose, slot};
use crate::components::figure::{FigureRole, figure, lines_from_bits};
use crate::components::glyph::{hexagram_glyph, trigram_caption};
use crate::components::section::{RowFlags, group, line_row, section, text_row, use_of_row};
use crate::copy;
use crate::state::{Route, Ui};
use crate::theme::{Theme, metrics};
use iching::{Hexagram, labels};
use rune::{El, Tx, col, el, row, text};
use rune_kit::{Button, ButtonVariant, IconButton, IconButtonVariant, glyphs};

pub fn pane(ui: &Ui, th: &Theme, n: u8) -> Pane {
    let lib = ui.lib;
    let h = lib.hexagram(n);
    let k = &th.kit;
    let from_library = !matches!(actions::back_target(ui), Route::Reading(_));
    let (t, c) = (h.text(ui.settings.translation), &h.commentary);
    let note = |part: &str, about: &str, body: &str| {
        disclosure(ui, th, slot("hexagram", n, part), about, body)
    };
    let mut blocks: Vec<(&str, El)> = vec![("names", names(ui, th, h))];
    if ui.settings.translation.has_commentary() {
        blocks.push(("overview", prose(th, &c.overview).px(metrics::SPACE[2])));
    }
    blocks.extend([
        (
            "text",
            group(
                th,
                vec![
                    text_row(
                        th,
                        copy::JUDGMENT,
                        &t.judgment,
                        false,
                        note("judgment", "the Judgment", &c.judgment),
                    ),
                    text_row(
                        th,
                        copy::IMAGE,
                        &t.image,
                        false,
                        note("image", "the Image", &c.image),
                    ),
                ],
            ),
        ),
        ("lines", lines(ui, th, h)),
        (
            "footer",
            footer(
                th,
                lib.hexagram(actions::wrap_hexagram(n, -1)),
                lib.hexagram(actions::wrap_hexagram(n, 1)),
            ),
        ),
    ]);
    let mut page = col()
        .key(format!("hexagram/{n}"))
        .w_full()
        .max_w(metrics::READING_MAX_W)
        .pt(metrics::SPACE[5])
        .gap(metrics::SECTION_GAP);
    for (i, (name, b)) in blocks.drain(..).enumerate() {
        page = page.child(stagger(b.key(format!("hexagram/{name}")), i));
    }
    let mut pane = Pane::new(
        format!("hexagram/{n}"),
        copy::hexagram_title(n, &h.english),
        page,
    );
    pane.lead = Some(
        IconButton::new(&glyphs::CHEVRON_LEFT)
            .variant(IconButtonVariant::Ghost)
            .label(copy::back_to(from_library))
            .help(copy::back_to(from_library))
            .on_press(actions::go_back)
            .build(k)
            .key("hexagram/back"),
    );
    pane.actions = vec![
        IconButton::new(&glyphs::CHEVRON_LEFT)
            .variant(IconButtonVariant::Ghost)
            .label(copy::PREVIOUS_HEXAGRAM)
            .help(copy::PREVIOUS_HEXAGRAM)
            .shortcut("\u{2190}")
            .on_press(|ui: &mut Ui| actions::step_hexagram(ui, -1))
            .build(k)
            .key("hexagram/prev"),
        IconButton::new(&glyphs::CHEVRON_RIGHT)
            .variant(IconButtonVariant::Ghost)
            .label(copy::NEXT_HEXAGRAM)
            .help(copy::NEXT_HEXAGRAM)
            .shortcut("\u{2192}")
            .on_press(|ui: &mut Ui| actions::step_hexagram(ui, 1))
            .build(k)
            .key("hexagram/next"),
        Button::new(copy::COPY)
            .variant(ButtonVariant::Contrast)
            .shortcut(crate::keys::copy_for_chat())
            .on_press(|ui: &mut Ui, tx: &mut Tx| actions::copy_hexagram(ui, tx))
            .build(k)
            .key("hexagram/copy")
            .label(copy::COPY_HEXAGRAM),
    ];
    pane
}

/// The large figure beside the number, symbol, names and trigram caption.
fn names(ui: &Ui, th: &Theme, h: &Hexagram) -> El {
    let c = &th.c;
    let fig = figure(
        th,
        &lines_from_bits(h.bits),
        FigureRole::Plain,
        metrics::FIG_LG,
        &h.number.to_string(),
        Some(h),
    );
    let text_col = col()
        .grow(1.0)
        .min_w(0.0)
        .gap(metrics::SPACE[2])
        .child(
            row()
                .items_center()
                .gap(metrics::SPACE[4])
                .child(hexagram_glyph(h.bits, 26.0, c.ink))
                .child(
                    text(h.number.to_string())
                        .font(th.t.headline)
                        .color(c.ink_muted),
                ),
        )
        .child(
            text(h.english.clone())
                .font(th.t.display)
                .color(c.ink)
                .wrap()
                .w_full(),
        )
        .child(
            text(copy::pinyin_legge(&h.pinyin, &h.legge_name))
                .font(th.t.ui)
                .color(c.ink_muted),
        )
        .child(trigram_caption(th, ui.lib, h, th.t.ui, 16.0));
    row()
        .w_full()
        .items_center()
        .gap(metrics::SPACE[9])
        .child(el().w(metrics::FIG_LG).child(fig))
        .child(text_col)
}

/// All six lines, top line first as in the book, then the use-of text for 1 and 2.
fn lines(ui: &Ui, th: &Theme, h: &Hexagram) -> El {
    let (t, c) = (h.text(ui.settings.translation), &h.commentary);
    let mut rows: Vec<El> = (1..=6u8)
        .rev()
        .map(|pos| {
            let yang = h.bits.line(pos);
            let value = if yang {
                iching::LineValue::YoungYang
            } else {
                iching::LineValue::YoungYin
            };
            let label = labels::line_label(yang, pos);
            let note = disclosure(
                ui,
                th,
                slot("hexagram", h.number, &format!("line/{pos}")),
                &format!("the line {label}"),
                &c.lines[pos as usize - 1],
            );
            line_row(
                th,
                value,
                &label,
                &t.lines[pos as usize - 1],
                RowFlags::default(),
                note,
            )
        })
        .collect();
    if let Some(u) = &t.use_of {
        let title = copy::use_of_title(h.number);
        let note = c.use_of.as_deref().and_then(|b| {
            disclosure(
                ui,
                th,
                slot("hexagram", h.number, "use-of"),
                &format!("the {}", title.to_lowercase()),
                b,
            )
        });
        rows.push(use_of_row(th, &title, u, false, note));
    }
    section(th, copy::LINES_HEADING, rows)
}

/// "‹ 2 Kūn" and "4 Méng ›".
fn footer(th: &Theme, prev: &Hexagram, next: &Hexagram) -> El {
    let k = &th.kit;
    row()
        .w_full()
        .justify_between()
        .child(
            Button::new(copy::prev_label(prev.number, &prev.english))
                .variant(ButtonVariant::Ghost)
                .shortcut(crate::keys::previous_hexagram())
                .on_press(|ui: &mut Ui| actions::step_hexagram(ui, -1))
                .build(k)
                .key("hexagram/foot-prev"),
        )
        .child(
            Button::new(copy::next_label(next.number, &next.english))
                .variant(ButtonVariant::Ghost)
                .shortcut(crate::keys::next_hexagram())
                .on_press(|ui: &mut Ui| actions::step_hexagram(ui, 1))
                .build(k)
                .key("hexagram/foot-next"),
        )
}
