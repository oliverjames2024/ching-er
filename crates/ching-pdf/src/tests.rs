use super::*;
use crate::fonts::{Face, Fonts};
use crate::palette::{ACCENT, INK, accent_changed};
use crate::samples::{LONG, NOTES, SHORT, reading};
use crate::text::{smarten, wrap};
use iching::LineValue;

fn lib() -> &'static Library {
    Library::bundled()
}

fn laid(values: [u8; 6], q: &str, notes: &str, tr: Translation) -> Layout {
    layout(&reading(values, q, notes), lib(), tr, 0, Paper::A4)
}

fn texts(l: &Layout) -> Vec<String> {
    l.pages
        .iter()
        .flat_map(|p| p.items.iter())
        .filter_map(|i| match i {
            Item::Text { text, .. } => Some(text.clone()),
            _ => None,
        })
        .collect()
}

#[test]
fn a_pdf_is_produced() {
    let r = reading([7, 8, 8, 6, 7, 8], SHORT, NOTES);
    let pdf = reading_pdf(&r, lib(), Translation::Wilhelm, 0, Paper::A4).unwrap();
    assert!(pdf.starts_with(b"%PDF-"));
    assert!(pdf.len() > 5_000);
}

#[test]
fn the_text_layer_holds_the_question_and_names() {
    let l = laid([7, 8, 8, 6, 7, 8], SHORT, "", Translation::Wilhelm);
    let all = texts(&l).join("\n");
    assert!(all.contains("\u{201c}Should I take the new job?\u{201d}"));
    assert!(all.contains("Zhūn") && all.contains("Following"));
    assert!(all.contains("Six in the fourth place"));
    assert!(all.contains("Water over") && all.contains("Lake over"));
}

#[test]
fn every_page_has_its_footer() {
    let l = laid([9, 9, 9, 9, 9, 9], "", "", Translation::Wilhelm);
    let n = l.pages.len();
    assert!(n > 2);
    for (i, p) in l.pages.iter().enumerate() {
        let t: Vec<_> = p
            .items
            .iter()
            .filter_map(|it| match it {
                Item::Text { text, .. } => Some(text.as_str()),
                _ => None,
            })
            .collect();
        assert!(t.contains(&format!("{} / {n}", i + 1).as_str()));
        assert!(t.contains(&"Ching-er \u{b7} March 4, 2027"));
    }
}

#[test]
fn nothing_leaves_the_margins_and_no_heading_ends_a_page() {
    for (_, values, q, notes) in samples::all() {
        for tr in Translation::ALL {
            let l = laid(values, q, notes, tr);
            let g = l.geom;
            for p in &l.pages {
                for it in &p.items {
                    if let Item::Text { x, y, text, .. } = it {
                        assert!(*x >= g.left - 0.5, "{text}");
                        if *y < g.footer_y - 1.0 {
                            assert!(*y <= g.bottom, "{text} at {y}");
                        }
                    }
                }
                let content_bottom = p
                    .items
                    .iter()
                    .filter_map(|i| match i {
                        Item::Text { y, .. } if *y < g.footer_y - 1.0 => Some(*y),
                        _ => None,
                    })
                    .fold(0.0, f32::max);
                for it in &p.items {
                    if let Item::Text {
                        y,
                        text,
                        face: Face::Semibold,
                        size,
                        ..
                    } = it
                        && (*size - 9.5).abs() < 0.01
                        && (text.starts_with("Primary")
                            || text.starts_with("Relating")
                            || text.starts_with("Changing")
                            || text.starts_with("Unchanging")
                            || text == "Notes")
                    {
                        assert!(content_bottom - *y > 30.0, "heading stranded: {text}");
                    }
                }
            }
        }
    }
}

#[test]
fn legge_has_no_commentary_and_wilhelm_does() {
    let v = [9, 6, 8, 6, 9, 7];
    let legge = texts(&laid(v, SHORT, "", Translation::Legge));
    assert!(!legge.iter().any(|t| t == "Commentary"));
    assert!(legge.iter().any(|t| t.contains("James Legge")));
    let wilhelm = texts(&laid(v, SHORT, "", Translation::Wilhelm));
    assert!(wilhelm.iter().any(|t| t == "Commentary"));
    assert!(wilhelm.iter().any(|t| t.contains("Richard Wilhelm")));
}

#[test]
fn notes_and_long_questions_appear_in_full() {
    let l = laid([7, 8, 8, 6, 7, 8], LONG, NOTES, Translation::Wilhelm);
    let all = texts(&l).join(" ");
    assert!(all.contains("Your question") && all.contains("Notes"));
    assert!(all.contains("What is the right way to think about this decision?"));
    assert!(all.contains("week\u{2019}s extension"));
    assert!(
        !all.contains("I Ching reading"),
        "a long question has no title"
    );
}

#[test]
fn figure_proportions_match_the_app() {
    let cast = [7, 8, 8, 6, 7, 7].map(|v| LineValue::from_sum(v).unwrap());
    let w = 168.0;
    let items = figure::figure(&cast, figure::Role::Primary, 0.0, 0.0, w);
    let bars: Vec<_> = items
        .iter()
        .filter_map(|i| match i {
            Item::Round {
                x,
                y,
                w,
                h,
                r,
                color,
            } => Some((*x, *y, *w, *h, *r, *color)),
            _ => None,
        })
        .collect();
    // Five rows of two bars (yin) and one of one (yang): 3 yang lines + 3 yin lines.
    assert_eq!(bars.len(), 9);
    let (_, y0, w0, h, r, _) = bars[0];
    assert_eq!(y0, 0.0);
    assert_eq!(w0, w, "top line is yang: one full bar");
    assert!((h - w * 0.09).abs() < 1e-4 && (r - h * 0.25).abs() < 1e-4);
    // Second row starts one line plus one gap lower.
    assert!((bars[1].1 - (h + w * 0.075)).abs() < 1e-3);
    // A yin line: two bars split by 16% of the width.
    let yin = bars.iter().find(|b| b.2 < w).unwrap();
    assert!((w - 2.0 * yin.2 - w * 0.16).abs() < 1e-3);
    assert!((figure::height(w) - (6.0 * h + 5.0 * w * 0.075)).abs() < 1e-3);
    // The changing line (position 4, yin 6) is accent with a cross; others ink.
    assert!(bars.iter().any(|b| b.5 == ACCENT) && bars.iter().any(|b| b.5 == INK));
    let strokes = items
        .iter()
        .filter(|i| matches!(i, Item::Stroke { .. }))
        .count();
    assert_eq!(strokes, 2, "one old yin: a cross of two strokes");
    // The relating figure paints the changed line in the soft accent and has no marker.
    let rel = figure::figure(&cast, figure::Role::Relating, 0.0, 0.0, w);
    assert!(
        rel.iter()
            .any(|i| matches!(i, Item::Round { color, .. } if *color == accent_changed()))
    );
    assert!(
        !rel.iter()
            .any(|i| matches!(i, Item::Stroke { .. } | Item::Ring { .. }))
    );
}

#[test]
fn old_yang_is_a_ring() {
    let cast = [9, 8, 8, 7, 7, 8].map(|v| LineValue::from_sum(v).unwrap());
    let items = figure::figure(&cast, figure::Role::Primary, 0.0, 0.0, 168.0);
    assert_eq!(
        items
            .iter()
            .filter(|i| matches!(i, Item::Ring { .. }))
            .count(),
        1
    );
}

#[test]
fn every_character_of_the_text_has_a_glyph() {
    let fonts = Fonts::load();
    for h in lib().all() {
        let mut all = vec![h.english.clone(), h.pinyin.clone()];
        for t in [&h.text.wilhelm, &h.text.legge] {
            all.push(t.judgment.clone());
            all.push(t.image.clone());
            all.extend(t.lines.iter().cloned());
            all.extend(t.use_of.clone());
        }
        all.push(h.commentary.judgment.clone());
        all.extend(h.commentary.lines.iter().cloned());
        all.extend(h.commentary.use_of.clone());
        for s in all {
            for c in smarten(&s).chars().filter(|c| *c != '\n') {
                for face in [Face::Regular, Face::Semibold] {
                    assert!(
                        fonts.has(face, c),
                        "{} lacks {c:?} (U+{:04X})",
                        h.number,
                        c as u32
                    );
                }
            }
        }
    }
    for c in "\u{201c}\u{201d}\u{2018}\u{2019}\u{2014}\u{b7}\u{2026}".chars() {
        assert!(fonts.has(Face::Italic, c));
    }
    assert_eq!(fonts.printable(Face::Regular, "a\u{4e2d}b"), "a?b");
}

#[test]
fn quotes_and_dashes_are_typographic() {
    assert_eq!(
        smarten("\"Ch'ien\" -- it's 'odd'"),
        "\u{201c}Ch\u{2019}ien\u{201d} \u{2014} it\u{2019}s \u{2018}odd\u{2019}"
    );
}

#[test]
fn wrapping_breaks_at_spaces_and_respects_the_width() {
    let fonts = Fonts::load();
    let text = "The quick brown fox jumps over the lazy dog and keeps running far away";
    let lines = wrap(&fonts, Face::Regular, 10.5, text, 150.0);
    assert!(lines.len() > 2);
    for l in &lines {
        assert!(l.width <= 150.0 + 0.01, "{l:?}");
    }
    assert_eq!(
        lines
            .iter()
            .map(|l| l.text.as_str())
            .collect::<Vec<_>>()
            .join(" "),
        text
    );
    let long = wrap(
        &fonts,
        Face::Regular,
        10.5,
        "Supercalifragilisticexpialidocious",
        60.0,
    );
    assert!(long.len() > 1 && long.iter().all(|l| l.width <= 60.01));
}

#[test]
fn paper_follows_the_region() {
    assert_eq!(Paper::for_locale("en-US"), Paper::Letter);
    assert_eq!(Paper::for_locale("en_CA.UTF-8"), Paper::Letter);
    assert_eq!(Paper::for_locale("fr-CA"), Paper::Letter);
    assert_eq!(Paper::for_locale("en-GB"), Paper::A4);
    assert_eq!(Paper::for_locale("de_DE.UTF-8"), Paper::A4);
    assert_eq!(Paper::for_locale("C"), Paper::A4);
    assert_eq!(Paper::for_locale(""), Paper::A4);
}
