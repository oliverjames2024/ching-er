//! The bundled hexagram library (`data/hexagrams.json`).

use crate::line::Bits;
use crate::translation::Translation;
use serde::Deserialize;
use std::sync::OnceLock;

const JSON: &str = include_str!("../../../data/hexagrams.json");

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TrigramId {
    Qian,
    Dui,
    Li,
    Zhen,
    Xun,
    Kan,
    Gen,
    Kun,
}

impl TrigramId {
    /// Matrix order: qian dui li zhen xun kan gen kun.
    pub const MATRIX_ORDER: [TrigramId; 8] = [
        TrigramId::Qian,
        TrigramId::Dui,
        TrigramId::Li,
        TrigramId::Zhen,
        TrigramId::Xun,
        TrigramId::Kan,
        TrigramId::Gen,
        TrigramId::Kun,
    ];

    fn index(self) -> usize {
        Self::MATRIX_ORDER
            .iter()
            .position(|&t| t == self)
            .expect("listed")
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct Trigram {
    pub id: TrigramId,
    pub symbol: String,
    pub pinyin: String,
    pub image: String,
    pub attribute: String,
    pub family: String,
    /// 3 bits, bottom line first.
    pub bits: Bits,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Hexagram {
    pub number: u8,
    pub symbol: String,
    pub pinyin: String,
    pub english: String,
    pub legge_name: String,
    pub lower: TrigramId,
    pub upper: TrigramId,
    pub bits: Bits,
    pub text: Texts,
    /// Wilhelm's commentary (only shown with his translation).
    pub commentary: Commentary,
}

/// The words of one translation. Verse lines are separated by `\n`.
#[derive(Debug, Clone, Deserialize)]
pub struct Passages {
    pub judgment: String,
    pub image: String,
    /// Index 0 is the bottom line.
    pub lines: Vec<String>,
    /// Hexagrams 1 and 2 only: all nines, all sixes.
    pub use_of: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Texts {
    pub wilhelm: Passages,
    pub legge: Passages,
}

/// Wilhelm's commentary. Paragraphs are separated by `\n\n`.
#[derive(Debug, Clone, Deserialize)]
pub struct Commentary {
    pub overview: String,
    pub judgment: String,
    pub image: String,
    /// Index 0 is the bottom line.
    pub lines: Vec<String>,
    pub use_of: Option<String>,
}

impl Hexagram {
    /// The Judgment, Image and line texts of a translation.
    pub fn text(&self, t: Translation) -> &Passages {
        match t {
            Translation::Wilhelm => &self.text.wilhelm,
            Translation::Legge => &self.text.legge,
        }
    }
}

#[derive(Deserialize)]
struct Raw {
    schema: u32,
    trigrams: Vec<Trigram>,
    hexagrams: Vec<Hexagram>,
}

#[derive(Debug)]
pub struct Library {
    hexagrams: Vec<Hexagram>,
    trigrams: Vec<Trigram>, // matrix order
    by_bits: [u8; 64],      // bits -> index into `hexagrams`
}

impl Library {
    /// The embedded library, parsed once.
    pub fn bundled() -> &'static Library {
        static LIB: OnceLock<Library> = OnceLock::new();
        LIB.get_or_init(|| Library::parse(JSON).expect("bundled hexagrams.json is valid"))
    }

    pub fn parse(json: &str) -> Result<Library, String> {
        let raw: Raw = serde_json::from_str(json).map_err(|e| e.to_string())?;
        if raw.schema != 2 {
            return Err(format!("unsupported data schema {}", raw.schema));
        }
        if raw.trigrams.len() != 8 {
            return Err("expected 8 trigrams".into());
        }
        let mut trigrams: Vec<Option<Trigram>> = vec![None; 8];
        for t in raw.trigrams {
            let i = t.id.index();
            if trigrams[i].replace(t).is_some() {
                return Err("duplicate trigram".into());
            }
        }
        let trigrams: Vec<Trigram> = trigrams.into_iter().flatten().collect();
        if trigrams.len() != 8 {
            return Err("missing trigram".into());
        }
        if raw.hexagrams.len() != 64 {
            return Err("expected 64 hexagrams".into());
        }
        let mut by_bits = [u8::MAX; 64];
        for (i, h) in raw.hexagrams.iter().enumerate() {
            if h.number as usize != i + 1 {
                return Err(format!("hexagram {} out of order", h.number));
            }
            for t in Translation::ALL {
                let p = h.text(t);
                if p.lines.len() != 6 || p.use_of.is_some() != (h.number <= 2) {
                    return Err(format!("hexagram {} has malformed {t:?} text", h.number));
                }
            }
            if h.commentary.lines.len() != 6 || h.commentary.use_of.is_some() != (h.number <= 2) {
                return Err(format!("hexagram {} has malformed commentary", h.number));
            }
            let lo = &trigrams[h.lower.index()];
            let up = &trigrams[h.upper.index()];
            if h.bits != Bits::from_trigrams(lo.bits.0, up.bits.0) {
                return Err(format!(
                    "hexagram {} bits disagree with its trigrams",
                    h.number
                ));
            }
            let slot = &mut by_bits[h.bits.0 as usize & 63];
            if *slot != u8::MAX {
                return Err(format!("hexagram {} repeats a bit pattern", h.number));
            }
            *slot = i as u8;
        }
        Ok(Library {
            hexagrams: raw.hexagrams,
            trigrams,
            by_bits,
        })
    }

    /// 1..=64; panics otherwise.
    pub fn hexagram(&self, number: u8) -> &Hexagram {
        &self.hexagrams[number as usize - 1]
    }

    pub fn by_bits(&self, bits: Bits) -> &Hexagram {
        &self.hexagrams[self.by_bits[(bits.0 & Bits::MASK) as usize] as usize]
    }

    pub fn trigram(&self, id: TrigramId) -> &Trigram {
        &self.trigrams[id.index()]
    }

    /// King Wen order.
    pub fn all(&self) -> &[Hexagram] {
        &self.hexagrams
    }

    pub fn trigrams_in_matrix_order(&self) -> [TrigramId; 8] {
        TrigramId::MATRIX_ORDER
    }
}

#[cfg(test)]
mod tests;
