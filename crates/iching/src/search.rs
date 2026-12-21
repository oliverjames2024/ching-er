//! Search normalisation and matching (DOMAIN §8).

use crate::data::{Hexagram, Library};
use crate::reading::Reading;
use crate::translation::Translation;
use unicode_normalization::UnicodeNormalization;
use unicode_normalization::char::is_combining_mark;

/// Lowercase, strip combining marks (after NFD), and collapse whitespace.
pub fn fold(s: &str) -> String {
    let stripped: String = s.nfd().filter(|c| !is_combining_mark(*c)).collect();
    stripped
        .to_lowercase()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

fn digits(q: &str) -> Option<u32> {
    if !q.is_empty() && q.chars().all(|c| c.is_ascii_digit()) {
        q.parse().ok()
    } else {
        None
    }
}

/// Library search: number (exact when all digits), English name, pinyin, Legge's name, and the
/// Judgment, Image and line texts of either translation.
pub fn matches_hexagram(h: &Hexagram, query: &str) -> bool {
    let q = fold(query);
    if q.is_empty() {
        return true;
    }
    if let Some(n) = digits(&q) {
        return h.number as u32 == n;
    }
    let names = [&h.english, &h.pinyin, &h.legge_name];
    if names.iter().any(|f| fold(f).contains(&q)) {
        return true;
    }
    Translation::ALL.iter().any(|&t| {
        let p = h.text(t);
        [&p.judgment, &p.image]
            .into_iter()
            .chain(&p.lines)
            .chain(&p.use_of)
            .any(|f| fold(f).contains(&q))
    })
}

/// History search: question, notes, hexagram number, English name, pinyin (primary hexagram).
pub fn matches_reading(r: &Reading, lib: &Library, query: &str) -> bool {
    let q = fold(query);
    if q.is_empty() {
        return true;
    }
    let h = r.primary_hexagram(lib);
    if let Some(n) = digits(&q) {
        return h.number as u32 == n;
    }
    [&r.question, &r.notes, &h.english, &h.pinyin]
        .iter()
        .any(|f| fold(f).contains(&q))
}

#[cfg(test)]
mod tests;
