//! Export formats (DOMAIN §7): chat text, markdown file, and hexagram-detail chat copy.
//!
//! `utc_offset_secs` is the local UTC offset used to render the cast time; the domain crate
//! has no time-zone database, so the app passes it in.

use crate::data::{Hexagram, Library};
use crate::guidance::Guidance;
use crate::labels::{image_caption, line_label, long_datetime, method_export_name};
use crate::reading::Reading;

const CHAT_CREDIT: &str = "(Text: James Legge's translation of the I Ching, 1882.)";
const FILE_CREDIT: &str = "*Text: James Legge, The Yî King (1882).*";
const LEGEND: &str =
    "(6 = old yin, changing · 7 = young yang · 8 = young yin · 9 = old yang, changing)";

fn join(blocks: &[String]) -> String {
    let mut s = blocks.join("\n\n");
    s.push('\n');
    s
}

fn hex_title(h: &Hexagram) -> String {
    format!("{} {}: {}", h.number, h.pinyin, h.english)
}

fn hex_summary(lib: &Library, h: &Hexagram) -> String {
    format!(
        "{} {} {}, {} ({})",
        h.number,
        h.pinyin,
        h.symbol,
        h.english,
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

fn body(r: &Reading, lib: &Library, offset: i32, blocks: &mut Vec<String>) {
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

    blocks.push(format!("## {}", hex_title(primary)));
    blocks.push(format!("**Judgment:** {}", primary.judgment));
    blocks.push(format!("**Image:** {}", primary.image));

    if !changing.is_empty() {
        blocks.push(format!("## Changing {noun}"));
        for &p in &changing {
            let label = line_label(r.primary().line(p), p);
            blocks.push(format!("**{label}:** {}", primary.lines[p as usize - 1]));
        }
        if let Guidance::UseOf { hexagram } = guidance {
            let word = if hexagram == 1 { "nines" } else { "sixes" };
            blocks.push(format!("## All lines changing: the use of {word}"));
            blocks.push(primary.use_of.clone().unwrap_or_default());
        }
    }

    if let (Some(rel), Some(rel_bits)) = (relating, r.relating()) {
        blocks.push(format!("## {}", hex_title(rel)));
        blocks.push(format!("**Judgment:** {}", rel.judgment));
        blocks.push(format!("**Image:** {}", rel.image));
        let statics: &[u8] = match guidance {
            Guidance::RelatingStaticLines { lower, upper } => &[lower, upper],
            Guidance::RelatingStaticLine { line } => &[line],
            _ => &[],
        };
        if !statics.is_empty() {
            blocks.push(format!(
                "## Unchanging lines (read in {} {})",
                rel.number, rel.pinyin
            ));
            for &p in statics {
                let label = line_label(rel_bits.line(p), p);
                blocks.push(format!("**{label}:** {}", rel.lines[p as usize - 1]));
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
pub fn chat(r: &Reading, lib: &Library, utc_offset_secs: i32) -> String {
    let mut blocks = vec![
        "I consulted the I Ching and would like to talk the reading over with you.".to_string(),
    ];
    let q = question_text(r);
    blocks.push(if q.is_empty() {
        "**My question:** I didn't write one down; I just held the situation in mind.".into()
    } else {
        format!("**My question:** {q}")
    });
    body(r, lib, utc_offset_secs, &mut blocks);
    blocks.push(CHAT_CREDIT.into());
    join(&blocks)
}

/// The Markdown file written by "Export…".
pub fn markdown(r: &Reading, lib: &Library, utc_offset_secs: i32) -> String {
    let q = question_text(r);
    let title = if q.is_empty() { "Untitled reading" } else { q };
    let mut blocks = vec![format!("# {title}")];
    body(r, lib, utc_offset_secs, &mut blocks);
    blocks.push(FILE_CREDIT.into());
    join(&blocks)
}

/// "Copy for chat" on the hexagram detail screen (no cast).
pub fn hexagram_chat(lib: &Library, number: u8) -> String {
    let h = lib.hexagram(number);
    let mut blocks = vec![
        format!(
            "I'm looking at I Ching hexagram {}, {} {}, {} ({}).",
            h.number,
            h.pinyin,
            h.symbol,
            h.english,
            image_caption(lib, h)
        ),
        format!("**Judgment:** {}", h.judgment),
        format!("**Image:** {}", h.image),
    ];
    for p in 1..=6u8 {
        let label = line_label(h.bits.line(p), p);
        blocks.push(format!("**{label}:** {}", h.lines[p as usize - 1]));
    }
    if let Some(u) = &h.use_of {
        let word = if h.number == 1 { "nines" } else { "sixes" };
        blocks.push(format!("**Use of {word}:** {u}"));
    }
    blocks.push(CHAT_CREDIT.into());
    join(&blocks)
}

#[cfg(test)]
mod tests;
