//! Export formats (DOMAIN §7): chat text, markdown file, and hexagram-detail chat copy.
//!
//! `utc_offset_secs` is the local UTC offset used to render the cast time; the domain crate
//! has no time-zone database, so the app passes it in.

use crate::data::{Hexagram, Library};
use crate::guidance::Guidance;
use crate::labels::{image_caption, line_label, long_datetime, method_export_name};
use crate::reading::Reading;
use crate::translation::Translation;

/// What differs between the chat text and the Markdown file: the translation, how verse line
/// breaks are written, and whether Wilhelm's commentary is included.
#[derive(Clone, Copy)]
struct Style {
    tr: Translation,
    markdown: bool,
}

impl Style {
    /// Verse breaks become single spaces in chat (one paragraph per passage) and hard line
    /// breaks (two trailing spaces) in Markdown.
    fn verse(self, s: &str) -> String {
        s.replace('\n', if self.markdown { "  \n" } else { " " })
    }

    /// `**Label:** verse`.
    fn passage(self, label: &str, s: &str) -> String {
        format!("**{label}:** {}", self.verse(s))
    }

    /// The commentary block that follows a passage: Markdown file with Wilhelm only.
    fn commentary(self, s: &str) -> Option<String> {
        if !(self.markdown && self.tr.has_commentary()) {
            return None;
        }
        let paras: Vec<&str> = s.split("\n\n").collect();
        Some(format!("> **Commentary:** {}", paras.join("\n>\n> ")))
    }

    fn push_commentary(self, blocks: &mut Vec<String>, s: &str) {
        blocks.extend(self.commentary(s));
    }
}
const LEGEND: &str =
    "(6 = old yin, changing · 7 = young yang · 8 = young yin · 9 = old yang, changing)";

fn join(blocks: &[String]) -> String {
    let mut s = blocks.join("\n\n");
    s.push('\n');
    s
}

fn hex_title(h: &Hexagram) -> String {
    format!("{} {} ({})", h.number, h.english, h.pinyin)
}

fn hex_summary(lib: &Library, h: &Hexagram) -> String {
    format!(
        "{} {} {} ({}; {})",
        h.number,
        h.english,
        h.symbol,
        h.pinyin,
        image_caption(lib, h)
    )
}

fn list_positions(p: &[u8]) -> String {
    match p {
        [] => "none".into(),
        [one] => one.to_string(),
        [init @ .., last] => {
            let head: Vec<String> = init.iter().map(u8::to_string).collect();
            format!("{} and {last}", head.join(", "))
        }
    }
}

fn question_text(r: &Reading) -> &str {
    r.question.trim()
}

/// A multi-line question as a Markdown blockquote: every line kept, paragraph breaks as bare `>`.
fn quote(text: &str) -> String {
    text.lines()
        .map(|l| {
            let l = l.trim_end();
            if l.is_empty() {
                ">".to_string()
            } else {
                format!("> {l}")
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn body(r: &Reading, lib: &Library, st: Style, offset: i32, blocks: &mut Vec<String>) {
    let primary = r.primary_hexagram(lib);
    let relating = r.relating_hexagram(lib);
    let changing = r.changing_lines();
    let guidance = r.guidance(lib);

    let lines: Vec<String> = r.values().iter().map(u8::to_string).collect();
    blocks.push(format!(
        "**Cast:** {}, {}\n**Lines, bottom to top:** {}\n{LEGEND}",
        long_datetime(r.created_at_ms, offset),
        method_export_name(r.method),
        lines.join(", ")
    ));

    let mut summary = vec![format!(
        "**Primary hexagram:** {}",
        hex_summary(lib, primary)
    )];
    let noun = if changing.len() == 1 { "line" } else { "lines" };
    summary.push(format!(
        "**Changing {noun}:** {}",
        list_positions(&changing)
    ));
    if let Some(rel) = relating {
        summary.push(format!("**Relating hexagram:** {}", hex_summary(lib, rel)));
    }
    summary.push(format!(
        "**Traditional emphasis (Zhu Xi):** {}",
        guidance.copy(lib, r.primary(), r.relating())
    ));
    blocks.push(summary.join("\n"));

    let ptext = primary.text(st.tr);
    blocks.push(format!("## {}", hex_title(primary)));
    blocks.push(st.passage("Judgment", &ptext.judgment));
    st.push_commentary(blocks, &primary.commentary.judgment);
    blocks.push(st.passage("Image", &ptext.image));

    if !changing.is_empty() {
        blocks.push(format!("## Changing {noun}"));
        for &p in &changing {
            let label = line_label(r.primary().line(p), p);
            blocks.push(st.passage(&label, &ptext.lines[p as usize - 1]));
            st.push_commentary(blocks, &primary.commentary.lines[p as usize - 1]);
        }
        if let Guidance::UseOf { hexagram } = guidance {
            let word = if hexagram == 1 { "nines" } else { "sixes" };
            blocks.push(format!("## All lines changing: the use of {word}"));
            blocks.push(st.verse(ptext.use_of.as_deref().unwrap_or_default()));
            if let Some(c) = &primary.commentary.use_of {
                st.push_commentary(blocks, c);
            }
        }
    }

    if let (Some(rel), Some(rel_bits)) = (relating, r.relating()) {
        let rtext = rel.text(st.tr);
        blocks.push(format!("## {}", hex_title(rel)));
        blocks.push(st.passage("Judgment", &rtext.judgment));
        st.push_commentary(blocks, &rel.commentary.judgment);
        blocks.push(st.passage("Image", &rtext.image));
        let statics: &[u8] = match guidance {
            Guidance::RelatingStaticLines { lower, upper } => &[lower, upper],
            Guidance::RelatingStaticLine { line } => &[line],
            _ => &[],
        };
        if !statics.is_empty() {
            blocks.push(format!(
                "## Unchanging lines (read in {} {})",
                rel.number, rel.english
            ));
            for &p in statics {
                let label = line_label(rel_bits.line(p), p);
                blocks.push(st.passage(&label, &rtext.lines[p as usize - 1]));
                st.push_commentary(blocks, &rel.commentary.lines[p as usize - 1]);
            }
        }
    }

    let notes = r.notes.trim();
    if !notes.is_empty() {
        blocks.push("## My notes".into());
        blocks.push(notes.to_string());
    }
}

/// "Copy for chat" text for a reading.
pub fn chat(r: &Reading, lib: &Library, tr: Translation, utc_offset_secs: i32) -> String {
    let st = Style {
        tr,
        markdown: false,
    };
    let mut blocks = vec![
        "I consulted the I Ching and would like to talk the reading over with you.".to_string(),
    ];
    let q = question_text(r);
    blocks.push(if q.is_empty() {
        "**My question:** I didn't write one down; I just held the situation in mind.".into()
    } else {
        // One line stays inline; a longer description goes below the label, paragraphs intact.
        if q.contains('\n') {
            format!("**My question:**\n\n{}", quote(q))
        } else {
            format!("**My question:** {q}")
        }
    });
    body(r, lib, st, utc_offset_secs, &mut blocks);
    blocks.push(tr.chat_credit().into());
    join(&blocks)
}

/// The Markdown file written by "Export…".
pub fn markdown(r: &Reading, lib: &Library, tr: Translation, utc_offset_secs: i32) -> String {
    let st = Style { tr, markdown: true };
    let q = question_text(r);
    // The title is the first line; the rest of a long question follows it as a blockquote.
    let (title, rest) = match q.split_once('\n') {
        _ if q.is_empty() => ("Untitled reading", ""),
        Some((first, rest)) => (first.trim_end(), rest.trim()),
        None => (q, ""),
    };
    let mut blocks = vec![format!("# {title}")];
    if !rest.is_empty() {
        blocks.push(quote(rest));
    }
    body(r, lib, st, utc_offset_secs, &mut blocks);
    blocks.push(tr.file_credit().into());
    join(&blocks)
}

/// "Copy for chat" on the hexagram detail screen (no cast). No commentary.
pub fn hexagram_chat(lib: &Library, tr: Translation, number: u8) -> String {
    let h = lib.hexagram(number);
    let st = Style {
        tr,
        markdown: false,
    };
    let t = h.text(tr);
    let mut blocks = vec![
        format!(
            "I'm looking at I Ching hexagram {}, {} {} ({}; {}).",
            h.number,
            h.english,
            h.symbol,
            h.pinyin,
            image_caption(lib, h)
        ),
        st.passage("Judgment", &t.judgment),
        st.passage("Image", &t.image),
    ];
    for p in 1..=6u8 {
        let label = line_label(h.bits.line(p), p);
        blocks.push(st.passage(&label, &t.lines[p as usize - 1]));
    }
    if let Some(u) = &t.use_of {
        let word = if h.number == 1 { "nines" } else { "sixes" };
        blocks.push(st.passage(&format!("Use of {word}"), u));
    }
    blocks.push(tr.chat_credit().into());
    join(&blocks)
}

#[cfg(test)]
mod tests;
