//! Typography helpers: curly quotes and dashes, and line breaking.
//!
//! Lines break only at spaces, after an em dash, or after a hyphen between letters. There is no
//! hyphenation. A word wider than the column is broken by letter as a last resort.

use crate::fonts::{Face, Fonts};

/// Straight quotes and `--` to their typographic forms. An apostrophe or quote opens after a
/// space, a bracket, a dash or another opening quote, and closes everywhere else.
pub fn smarten(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut prev: Option<char> = None;
    let mut chars = s.chars().peekable();
    while let Some(c) = chars.next() {
        let opens = prev.is_none_or(|p| {
            p.is_whitespace()
                || matches!(
                    p,
                    '(' | '[' | '{' | '\u{2014}' | '\u{2013}' | '\u{201c}' | '\u{2018}'
                )
        });
        let mapped = match c {
            '"' if opens => '\u{201c}',
            '"' => '\u{201d}',
            '\'' if opens => '\u{2018}',
            '\'' => '\u{2019}',
            '-' if chars.peek() == Some(&'-') => {
                chars.next();
                '\u{2014}'
            }
            c => c,
        };
        out.push(mapped);
        prev = Some(mapped);
    }
    out
}

/// One wrapped line and its width.
#[derive(Clone, Debug, PartialEq)]
pub struct Line {
    pub text: String,
    pub width: f32,
}

/// Splits at break opportunities; each atom keeps its trailing spaces.
fn atoms(text: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let mut start = 0;
    let chars: Vec<(usize, char)> = text.char_indices().collect();
    for (i, &(pos, c)) in chars.iter().enumerate() {
        let end = pos + c.len_utf8();
        let next = chars.get(i + 1).map(|&(_, n)| n);
        let prev = if i > 0 { Some(chars[i - 1].1) } else { None };
        let breaks = match c {
            ' ' => next != Some(' '),
            '\u{2014}' => next.is_some_and(|n| n != ' '),
            '-' => prev.is_some_and(char::is_alphabetic) && next.is_some_and(char::is_alphabetic),
            _ => false,
        };
        if breaks {
            out.push(&text[start..end]);
            start = end;
        }
    }
    if start < text.len() {
        out.push(&text[start..]);
    }
    out
}

/// Greedy wrap of a single paragraph (no newlines) to `max` points.
pub fn wrap(fonts: &Fonts, face: Face, size: f32, text: &str, max: f32) -> Vec<Line> {
    let w = |s: &str| fonts.width(face, size, s.trim_end());
    let mut lines: Vec<String> = Vec::new();
    let mut cur = String::new();
    for atom in atoms(text) {
        let joined = format!("{cur}{atom}");
        if cur.is_empty() || w(&joined) <= max {
            cur = joined;
            if w(&cur) > max {
                // A single word wider than the column: break it by letter.
                let mut piece = String::new();
                for ch in cur.chars() {
                    let mut t = piece.clone();
                    t.push(ch);
                    if !piece.is_empty() && w(&t) > max {
                        lines.push(std::mem::take(&mut piece));
                    }
                    piece.push(ch);
                }
                cur = piece;
            }
        } else {
            lines.push(std::mem::take(&mut cur));
            cur = atom.to_string();
        }
    }
    if !cur.is_empty() || lines.is_empty() {
        lines.push(cur);
    }
    lines
        .into_iter()
        .map(|l| {
            let text = l.trim_end().to_string();
            Line {
                width: fonts.width(face, size, &text),
                text,
            }
        })
        .collect()
}

/// Like [`wrap`], but with the narrowest column that keeps the same number of lines, so the
/// lines come out even. For titles, captions and centred sentences.
pub fn wrap_balanced(fonts: &Fonts, face: Face, size: f32, text: &str, max: f32) -> Vec<Line> {
    let best = wrap(fonts, face, size, text, max);
    if best.len() < 2 {
        return best;
    }
    let (mut lo, mut hi) = (max * 0.4, max);
    for _ in 0..14 {
        let mid = (lo + hi) / 2.0;
        if wrap(fonts, face, size, text, mid).len() == best.len() {
            hi = mid;
        } else {
            lo = mid;
        }
    }
    wrap(fonts, face, size, text, hi)
}

/// Splits on blank lines into paragraphs, dropping empty ones.
pub fn paragraphs(text: &str) -> Vec<&str> {
    text.split("\n\n")
        .map(str::trim)
        .filter(|p| !p.is_empty())
        .collect()
}
