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

/// "PRIMARY · 3 DIFFICULTY AT THE BEGINNING" (the caller's label component upper-cases it).
pub fn primary_heading(number: u8, english: &str) -> String {
    format!("Primary \u{b7} {number} {english}")
}

pub fn relating_heading(number: u8, english: &str) -> String {
    format!("Relating \u{b7} {number} {english}")
}

pub fn changing_lines_heading() -> &'static str {
    "Changing lines"
}

/// Accessible label of a coin (SPEC §9): "Coin 1: solid side, 3".
pub fn coin_label(n: u8, face: Coin) -> String {
    let side = match face {
        Coin::Plain => "solid side",
        Coin::Inscribed => "ring side",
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
        Some(h) => format!("Hexagram {}, {}, {}.", h.number, h.english, h.pinyin),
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

/// The quiet caption under the coins, split so the label can be inked on its own:
/// ("3 + 3 + 2 = 8 \u{b7} ", "young yin").
pub fn caption(toss: &iching::Toss, method: iching::CastMethod) -> (String, String) {
    use iching::CastMethod::*;
    let v = toss.value;
    let head = match (toss.coins, method) {
        (Some(c), _) => format!(
            "{} + {} + {} = {} \u{b7} ",
            c[0].value(),
            c[1].value(),
            c[2].value(),
            v.value()
        ),
        (None, YarrowOdds) => format!("Yarrow odds: {} \u{b7} ", v.value()),
        (None, _) => format!("Line {} \u{b7} ", v.value()),
    };
    (head, v.name().to_lowercase())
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

pub const COIN_HELP: &str = "Click to turn the coin";

// ---- Reading screen (SPEC §4, §6) ----

pub const YOUR_QUESTION: &str = "Your question";
pub const UNTITLED: &str = "Untitled reading";
pub const NO_CHANGING: &str = "No changing lines";
/// The primary button on a reading and on a hexagram page. Its accessible names are below.
pub const COPY: &str = "Copy";
pub const COPY_READING: &str = "Copy reading";
pub const COPY_HEXAGRAM: &str = "Copy hexagram";
pub const EXPORT: &str = "Export\u{2026}";
pub const COPY_QUESTION: &str = "Copy question";
pub const CAST_AGAIN: &str = "Cast again";
pub const DELETE_READING: &str = "Delete reading\u{2026}";
pub const MORE_ACTIONS: &str = "More actions";
pub const DELETE_TITLE: &str = "Delete this reading?";
pub const DELETE_BODY: &str = "It will be removed from your history. This can\u{2019}t be undone.";
pub const DELETE: &str = "Delete";
pub const NOTES_LABEL: &str = "Notes";
pub const NOTES_PLACEHOLDER: &str = "Your reflections";
pub const SAVED: &str = "Saved";
pub const EXPORT_TITLE: &str = "Export reading";

pub const TOAST_COPIED: &str = "Copied. Paste it into a chat to talk it over.";
pub const TOAST_QUESTION_COPIED: &str = "Question copied";
pub const TOAST_EXPORTED: &str = "Exported";
pub const TOAST_EXPORT_FAILED: &str = "Couldn\u{2019}t export the reading.";
pub const TOAST_SAVE_FAILED: &str =
    "Couldn\u{2019}t save your history. Changes are kept until you quit.";
pub const TOAST_HISTORY_CORRUPT: &str =
    "Couldn\u{2019}t read your history file. A backup was kept and a new history started.";

/// "Thursday, March 4, 2027 \u{b7} 9:41 AM \u{b7} Three coins".
pub fn reading_meta(c: &iching::labels::Civil, method: iching::CastMethod) -> String {
    format!(
        "{} \u{b7} {} \u{b7} {}",
        c.long_date(),
        c.time(),
        iching::labels::method_title(method)
    )
}

/// The default export file name: `Reading 2027-03-04 0941.md`.
pub fn export_file_name(c: &iching::labels::Civil) -> String {
    format!(
        "Reading {:04}-{:02}-{:02} {:02}{:02}.md",
        c.year, c.month, c.day, c.hour, c.minute
    )
}

pub fn quoted(question: &str) -> String {
    format!("\u{201c}{question}\u{201d}")
}

pub fn all_six_lines(english: &str) -> String {
    format!("All six lines of {english}")
}

pub fn unchanging_in(label: &str, english: &str) -> String {
    format!("{label} (unchanging, in {english})")
}

pub fn use_of_title(hexagram: u8) -> String {
    let word = if hexagram == 1 { "nines" } else { "sixes" };
    format!("All lines changing: the use of {word}")
}

/// "3 \u{b7} Zh\u{16b}n": the quiet line with a hexagram's number and pinyin.
pub fn number_pinyin(number: u8, pinyin: &str) -> String {
    format!("{number} \u{b7} {pinyin}")
}

// ---- Sidebar (SPEC §2.1) ----

pub const NEW_READING: &str = "New reading";
pub const LIBRARY: &str = "Library";
pub const SETTINGS: &str = "Settings";
pub const SEARCH_READINGS: &str = "Search readings";
pub const HISTORY_EMPTY: &str = "Your readings will appear here.";
pub const DELETE_MENU: &str = "Delete\u{2026}";
pub const DONE: &str = "Done";

pub fn no_matches(query: &str) -> String {
    format!("No readings match \u{201c}{}\u{201d}.", query.trim())
}

pub fn group_title(g: iching::labels::DateGroup) -> &'static str {
    use iching::labels::DateGroup::*;
    match g {
        Today => "Today",
        Yesterday => "Yesterday",
        Previous7 => "Previous 7 days",
        Earlier => "Earlier",
    }
}

/// "3 \u{b7} Difficulty at the Beginning \u{b7} 9:41 AM" for today, "\u{2026} \u{b7} Mar 4" otherwise.
pub fn history_meta(h: &Hexagram, c: &iching::labels::Civil, today: bool) -> String {
    let when = if today { c.time() } else { c.short_date() };
    format!("{} \u{b7} {} \u{b7} {when}", h.number, h.english)
}

/// What a screen reader hears for a history row: the question (or "Untitled reading"), the
/// hexagram it cast, the one it changed to, and when.
pub fn history_row_label(
    question: &str,
    h: &Hexagram,
    relating: Option<&Hexagram>,
    c: &iching::labels::Civil,
    today: bool,
) -> String {
    let title = if question.is_empty() {
        UNTITLED
    } else {
        question
    };
    let when = if today { c.time() } else { c.short_date() };
    let mut s = format!("{title}. Hexagram {}, {}", h.number, h.english);
    if let Some(r) = relating {
        s.push_str(&format!(
            ", changing to hexagram {}, {}",
            r.number, r.english
        ));
    }
    format!("{s}. {when}")
}

// ---- Pane headers (DESIGN §7) ----

pub const PANE_CAST: &str = "New reading";
pub const PANE_READING: &str = "Reading";
pub const PANE_LIBRARY: &str = "Library";

// ---- Library and hexagram pages (SPEC §5) ----

pub const KING_WEN: &str = "King Wen order";
pub const BY_TRIGRAMS: &str = "By trigrams";
pub const SEARCH_HEXAGRAMS: &str = "Search hexagrams";
pub const LIBRARY_VIEW_LABEL: &str = "Library view";
pub const NO_HEXAGRAMS: &str = "No hexagrams match.";
pub const LOWER_AXIS: &str = "Lower \u{2192}";
pub const UPPER_AXIS: &str = "Upper \u{2193}";
pub const LINES_HEADING: &str = "Lines";
pub const PREVIOUS_HEXAGRAM: &str = "Previous hexagram";
pub const NEXT_HEXAGRAM: &str = "Next hexagram";

pub fn back_to(library: bool) -> String {
    if library {
        "Back to Library".into()
    } else {
        "Back to Reading".into()
    }
}

/// "3 \u{b7} Difficulty at the Beginning": the pane title of a hexagram page.
pub fn hexagram_title(number: u8, english: &str) -> String {
    format!("{number} \u{b7} {english}")
}

/// The quiet line under a hexagram's English name: "Zh\u{16b}n \u{b7} Legge: Chun".
pub fn pinyin_legge(pinyin: &str, legge: &str) -> String {
    format!("{pinyin} \u{b7} Legge: {legge}")
}

/// "\u{2039} 2 The Receptive" and "4 Youthful Folly \u{203a}": the footer buttons.
pub fn prev_label(number: u8, english: &str) -> String {
    format!("\u{2039} {number} {english}")
}

pub fn next_label(number: u8, english: &str) -> String {
    format!("{number} {english} \u{203a}")
}

/// A trigram column or row header: "\u{2630} Heaven \u{b7} Qi\u{e1}n".
pub fn trigram_header(t: &iching::Trigram) -> String {
    format!("{} {} \u{b7} {}", t.symbol, t.image, t.pinyin)
}

pub fn open_hexagram(number: u8) -> String {
    format!("Open hexagram {number}")
}

// ---- Settings and About (SPEC §7) ----

pub const APPEARANCE: &str = "Appearance";
pub const APPEARANCE_OPTIONS: [&str; 3] = ["System", "Light", "Dark"];
pub const ANIMATION: &str = "Animation";
pub const ANIMATION_OPTIONS: [&str; 3] = ["Relaxed", "Normal", "Brisk"];
pub const EMPHASIS: &str = "Show traditional emphasis";
pub const EMPHASIS_HELP: &str = "Highlight the text Zhu Xi\u{2019}s rules give the most weight.";
pub const TRANSLATION: &str = "Translation";
pub const TRANSLATION_WILHELM: &str = "Wilhelm (modern English)";
pub const TRANSLATION_LEGGE: &str = "Legge (1882)";
pub const COMMENTARY: &str = "Commentary";

/// The screen-reader name of a commentary toggle: "Commentary on the Judgment".
pub fn commentary_on(passage: &str) -> String {
    format!("Commentary on {passage}")
}
pub const TEXT_SIZE: &str = "Reading text size";
pub const TEXT_SIZE_OPTIONS: [&str; 3] = ["Small", "Medium", "Large"];
pub const ABOUT_LINK: &str = "About Ching-er";
pub const APP_NAME: &str = "Ching-er";
pub const ABOUT_SOURCES: &str = "Each hexagram carries Richard Wilhelm\u{2019}s 1924 edition in the Simple I Ching English translation, with his commentary, or James Legge\u{2019}s 1882 translation if you prefer it (Settings), and the traditional guidance of Zhu Xi (1130\u{2013}1200) on which text matters most when lines change. Everything is stored on this computer, and nothing is sent anywhere.";
pub const ABOUT_RANDOMNESS: &str = "Each toss draws fresh randomness from your operating system's cryptographic random number generator at the moment you press Toss. Every coin is an independent fair coin, so the four kinds of line appear with their traditional odds: 1 in 8 for old yin and old yang, 3 in 8 for the young lines. The animation only shows a result that has already been drawn.";
pub const ABOUT_CREDITS: [&str; 5] = [
    "Default English text: Simple I Ching (simpleiching.netlify.app), Richard Wilhelm\u{2019}s 1924 German edition with his commentary, translated by Claude (Anthropic), 2026, edited by Jess Hewitt. CC0 1.0.",
    "Alternative English text: James Legge, The Y\u{ee} King (Sacred Books of the East, vol. 16, 1882), public domain.",
    "Hexagram structure checked against i-ching-hexagrams by FateTown (fatetown.com), CC BY 4.0.",
    "Typeface: Inter by Rasmus Andersson (SIL Open Font License 1.1), bundled with Rune.",
    "Built with Rune by Anomaly (MIT).",
];

pub const MADE_BY: &str = "Made by Oliver James";

pub fn version() -> String {
    format!("Version {}", env!("CARGO_PKG_VERSION"))
}
