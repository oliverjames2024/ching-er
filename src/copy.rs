//! Every user-facing UI string (English). The seam for any future localisation.
//!
//! Domain copy (guidance sentences, line labels, exports) lives in `crates/iching`.

use iching::{Coin, Hexagram, LineValue};

pub const JUDGMENT: &str = "Judgment";
pub const IMAGE: &str = "Image";
pub const CHANGING_TAG: &str = "changing";
pub const LEADS_BADGE: &str = "\u{2605} leads";
pub const GUIDANCE_INFO_LABEL: &str = "About this guidance";
pub const GUIDANCE_INFO_TIP: &str = "Zhu Xi\u{2019}s (1130\u{2013}1200) rules for which text carries the most weight. All of the text is shown either way.";
pub const COIN_UNSET_HINT: &str = "?";

/// "PRIMARY · 3 ZHŪN" (the caller's label component upper-cases it).
pub fn primary_heading(number: u8, pinyin: &str) -> String {
    format!("Primary \u{b7} {number} {pinyin}")
}

pub fn relating_heading(number: u8, pinyin: &str) -> String {
    format!("Relating \u{b7} {number} {pinyin}")
}

pub fn changing_lines_heading() -> &'static str {
    "Changing lines"
}

/// Accessible label of a coin (SPEC §9): "Coin 1: plain side, 3".
pub fn coin_label(n: u8, face: Coin) -> String {
    let side = match face {
        Coin::Plain => "plain side",
        Coin::Inscribed => "inscribed side",
    };
    format!("Coin {n}: {side}, {}", face.value())
}

pub const COIN_UNSET_LABEL: &str = "unset";

/// What a screen reader hears for a figure whose lines are `lines` (bottom first).
/// `changing`: name the changing lines (primary figure only). `plain`: yang/yin words instead
/// of the numbers 6 to 9 (library tiles, which have no cast).
pub fn figure_label(
    hex: Option<&Hexagram>,
    lines: &[LineValue; 6],
    changing: bool,
    plain: bool,
) -> String {
    let head = match hex {
        Some(h) => format!("Hexagram {}, {}, {}.", h.number, h.pinyin, h.english),
        None => "Hexagram.".to_string(),
    };
    let parts: Vec<String> = lines
        .iter()
        .map(|l| {
            let word = if plain {
                if l.is_yang() { "yang" } else { "yin" }
            } else {
                match l.value() {
                    6 => "six",
                    7 => "seven",
                    8 => "eight",
                    _ => "nine",
                }
            };
            if changing && l.is_changing() {
                format!("{word}, changing")
            } else {
                word.to_string()
            }
        })
        .collect();
    format!("{head} Lines from the bottom: {}.", parts.join("; "))
}
