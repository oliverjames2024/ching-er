//! A completed reading.

use crate::cast::{CastMethod, Toss};
use crate::data::{Hexagram, Library};
use crate::guidance::Guidance;
use crate::line::Bits;
use serde::{Deserialize, Serialize};

/// 32 lowercase hex characters.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct ReadingId(pub String);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reading {
    pub id: ReadingId,
    pub created_at_ms: i64,
    pub question: String,
    pub method: CastMethod,
    /// Index 0 is line 1 (bottom).
    pub tosses: [Toss; 6],
    pub notes: String,
}

impl Reading {
    pub fn primary(&self) -> Bits {
        let mut b = 0u8;
        for (i, t) in self.tosses.iter().enumerate() {
            b |= (t.value.is_yang() as u8) << i;
        }
        Bits(b)
    }

    /// The transformed hexagram; `None` when no line is changing.
    pub fn relating(&self) -> Option<Bits> {
        if self.changing_lines().is_empty() {
            return None;
        }
        let mut b = 0u8;
        for (i, t) in self.tosses.iter().enumerate() {
            b |= (t.value.changed().is_yang() as u8) << i;
        }
        Some(Bits(b))
    }

    /// 1-based positions, ascending.
    pub fn changing_lines(&self) -> Vec<u8> {
        (1..=6u8)
            .filter(|&p| self.tosses[p as usize - 1].value.is_changing())
            .collect()
    }

    pub fn primary_hexagram<'a>(&self, lib: &'a Library) -> &'a Hexagram {
        lib.by_bits(self.primary())
    }

    pub fn relating_hexagram<'a>(&self, lib: &'a Library) -> Option<&'a Hexagram> {
        self.relating().map(|b| lib.by_bits(b))
    }

    pub fn guidance(&self, lib: &Library) -> Guidance {
        Guidance::for_lines(&self.changing_lines(), self.primary_hexagram(lib).number)
    }

    /// The raw line values, bottom first.
    pub fn values(&self) -> [u8; 6] {
        self.tosses.map(|t| t.value.value())
    }
}

#[cfg(test)]
mod tests;
