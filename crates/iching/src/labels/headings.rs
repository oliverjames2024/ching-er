//! Headings and small labels shared by the screens and the PDF, so the two cannot drift apart.

use super::Civil;
use crate::cast::CastMethod;

pub const JUDGMENT: &str = "Judgment";
pub const IMAGE: &str = "Image";
pub const CHANGING_TAG: &str = "changing";
pub const LEADS: &str = "Leads";
pub const GUIDANCE_LABEL: &str = "What to read";
pub const YOUR_QUESTION: &str = "Your question";
pub const UNTITLED: &str = "Untitled reading";
pub const NO_CHANGING: &str = "No changing lines";
pub const NOTES_LABEL: &str = "Notes";

/// "Primary \u{b7} 3 Difficulty at the Beginning".
pub fn primary_heading(number: u8, english: &str) -> String {
    format!("Primary \u{b7} {number} {english}")
}

/// "Relating \u{b7} 17 Following".
pub fn relating_heading(number: u8, english: &str) -> String {
    format!("Relating \u{b7} {number} {english}")
}

/// "Changing lines", the way the screen words it.
pub fn changing_lines_heading() -> &'static str {
    "Changing lines"
}

/// "Nine at the beginning (unchanging, in Following)".
pub fn unchanging_in(label: &str, english: &str) -> String {
    format!("{label} (unchanging, in {english})")
}

/// "All lines changing: the use of nines" (hexagram 1) or "sixes".
pub fn use_of_title(hexagram: u8) -> String {
    let word = if hexagram == 1 { "nines" } else { "sixes" };
    format!("All lines changing: the use of {word}")
}

/// A question as a title: in curly quotes.
pub fn quoted(question: &str) -> String {
    format!("\u{201c}{question}\u{201d}")
}

/// "Thursday, March 4, 2027 \u{b7} 9:41 AM \u{b7} Three coins".
pub fn reading_meta(c: &Civil, method: CastMethod) -> String {
    format!(
        "{} \u{b7} {} \u{b7} {}",
        c.long_date(),
        c.time(),
        super::method_title(method)
    )
}

/// The default export file name without its extension: `Reading 2027-03-04 0941`.
pub fn export_file_stem(c: &Civil) -> String {
    format!(
        "Reading {:04}-{:02}-{:02} {:02}{:02}",
        c.year, c.month, c.day, c.hour, c.minute
    )
}

/// "Changing line" for one, "Changing lines" for several (the export's section heading).
pub fn changing_heading(count: usize) -> &'static str {
    if count == 1 {
        "Changing line"
    } else {
        "Changing lines"
    }
}

/// "Unchanging lines (read in 17 Following)".
pub fn unchanging_heading(number: u8, english: &str) -> String {
    format!("Unchanging lines (read in {number} {english})")
}
