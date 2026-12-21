//! Every user-facing UI string (English). The seam for any future localisation.
//!
//! Domain copy (guidance sentences, line labels, exports) lives in `crates/iching`.

use iching::{Coin, Hexagram, LineValue};

pub const JUDGMENT: &str = "Judgment";
pub const IMAGE: &str = "Image";
pub const CHANGING_TAG: &str = "changing";
pub const LEADS: &str = "Leads";
pub const GUIDANCE_LABEL: &str = "Traditional emphasis";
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

// ---- Cast screen (SPEC §3, §6) ----

pub const QUESTION_LABEL: &str = "What is your question?";
pub const QUESTION_PLACEHOLDER: &str = "Hold it in mind as you toss (optional)";
pub const METHOD_LABEL: &str = "Casting method";
pub const METHOD_LOCKED_HELP: &str = "Method is fixed once casting begins";
pub const START_OVER: &str = "Start over";
pub const START_OVER_TITLE: &str = "Start over?";
pub const START_OVER_BODY: &str = "The lines cast so far will be discarded.";
pub const CANCEL: &str = "Cancel";
pub const TOSS: &str = "Toss the coins";
pub const TOSS_YARROW: &str = "Draw a line";
pub const TOSS_ALL: &str = "Toss all";
pub const ADD_LINE: &str = "Add line";
pub const ADD_LINE_HELP: &str = "Or press 6, 7, 8 or 9 to add that line directly";
pub const SIX_TOSSES: &str = "Six tosses make a hexagram, from the bottom line up";
pub const ALL_SIX: &str = "All six lines are cast";
pub const FORMING_LABEL: &str = "Hexagram forming";
pub const YARROW_LABEL: &str = "Yarrow stalks";
pub const RANDOM_ERROR: &str =
    "System randomness is unavailable, so coins can\u{2019}t be tossed. Manual entry still works.";

pub const TRY_AGAIN: &str = "Try again";

pub fn line_n_of_6(n: usize) -> String {
    format!("Line {n} of 6")
}

pub fn forming_a11y(n: usize) -> String {
    format!("{FORMING_LABEL}: {n} of 6 lines cast")
}

/// The result chip: "3 + 2 + 2 = 7 \u{b7} Young yang \u{b7} changing".
pub fn chip_text(toss: &iching::Toss, method: iching::CastMethod) -> String {
    use iching::CastMethod::*;
    let v = toss.value;
    let mut s = match (toss.coins, method) {
        (Some(c), _) => format!(
            "{} + {} + {} = {} \u{b7} {}",
            c[0].value(),
            c[1].value(),
            c[2].value(),
            v.value(),
            v.name()
        ),
        (None, YarrowOdds) => format!("Yarrow odds: {} \u{b7} {}", v.value(), v.name()),
        (None, _) => format!("Line {} \u{b7} {}", v.value(), v.name()),
    };
    if v.is_changing() {
        s.push_str(" \u{b7} ");
        s.push_str(CHANGING_TAG);
    }
    s
}

/// The live sum while manual coins are being set: "3 + ? + 2".
pub fn manual_sum(coins: &[Option<Coin>; 3]) -> String {
    let part = |c: &Option<Coin>| c.map_or("?".to_string(), |c| c.value().to_string());
    format!(
        "{} + {} + {}",
        part(&coins[0]),
        part(&coins[1]),
        part(&coins[2])
    )
}

pub fn reading_placeholder_title(number: u8, pinyin: &str, english: &str) -> String {
    format!("{number} \u{b7} {pinyin} \u{b7} {english}")
}
pub const COIN_HELP: &str = "Click to turn the coin";
