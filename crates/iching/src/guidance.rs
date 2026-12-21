//! Traditional emphasis (Zhu Xi) for a reading, with its copy (DOMAIN §5).

use crate::data::Library;
use crate::labels::{line_label, line_label_lower};
use crate::line::Bits;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Guidance {
    PrimaryJudgment,
    OneLine { line: u8 },
    TwoLines { lower: u8, upper: u8 },
    BothJudgments,
    RelatingStaticLines { lower: u8, upper: u8 },
    RelatingStaticLine { line: u8 },
    UseOf { hexagram: u8 },
    RelatingJudgment,
}

impl Guidance {
    /// `changing` is the ascending 1-based list of changing positions.
    pub fn for_lines(changing: &[u8], primary_number: u8) -> Guidance {
        let statics: Vec<u8> = (1..=6).filter(|p| !changing.contains(p)).collect();
        match changing.len() {
            0 => Guidance::PrimaryJudgment,
            1 => Guidance::OneLine { line: changing[0] },
            2 => Guidance::TwoLines {
                lower: changing[0],
                upper: changing[1],
            },
            3 => Guidance::BothJudgments,
            4 => Guidance::RelatingStaticLines {
                lower: statics[0],
                upper: statics[1],
            },
            5 => Guidance::RelatingStaticLine { line: statics[0] },
            _ if primary_number <= 2 => Guidance::UseOf {
                hexagram: primary_number,
            },
            _ => Guidance::RelatingJudgment,
        }
    }

    /// The callout copy. `primary`/`relating` are the reading's bit patterns.
    pub fn copy(&self, lib: &Library, primary: Bits, relating: Option<Bits>) -> String {
        let p = lib.by_bits(primary);
        let r = relating.map(|b| lib.by_bits(b));
        let rp = r.map(|h| h.english.as_str()).unwrap_or("");
        // Natures: before-change nature in the primary; static lines are the same in both.
        let label = |pos: u8| line_label_lower(primary.line(pos), pos);
        let cap = |pos: u8| line_label(primary.line(pos), pos);
        match *self {
            Guidance::PrimaryJudgment => "Read the Judgment. No lines are changing.".into(),
            Guidance::OneLine { line } => {
                format!("Read {}, the only changing line.", label(line))
            }
            Guidance::TwoLines { upper, .. } => format!(
                "Read both changing lines. {}, the upper one, leads.",
                cap(upper)
            ),
            Guidance::BothJudgments => format!(
                "Read both Judgments: {} for now, {rp} for where it is going.",
                p.english
            ),
            Guidance::RelatingStaticLines { lower, .. } => format!(
                "Read the two lines that don\u{2019}t change, in {rp}. {}, the lower one, leads.",
                cap(lower)
            ),
            Guidance::RelatingStaticLine { line } => format!(
                "Read the one line that doesn\u{2019}t change, in {rp}: {}.",
                label(line)
            ),
            Guidance::UseOf { hexagram: 1 } => "Every line changes. Read the use of nines.".into(),
            Guidance::UseOf { .. } => "Every line changes. Read the use of sixes.".into(),
            Guidance::RelatingJudgment => {
                format!("Every line changes. Read the Judgment of {rp}.")
            }
        }
    }
}

#[cfg(test)]
mod tests;
