//! Lines, coins and the 6-bit hexagram pattern.

use serde::{Deserialize, Deserializer, Serialize};

/// A cast line value (the sum of three coins).
#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum LineValue {
    OldYin = 6,
    YoungYang = 7,
    YoungYin = 8,
    OldYang = 9,
}

impl LineValue {
    pub fn is_yang(self) -> bool {
        matches!(self, LineValue::YoungYang | LineValue::OldYang)
    }

    pub fn is_changing(self) -> bool {
        matches!(self, LineValue::OldYin | LineValue::OldYang)
    }

    pub fn changed(self) -> LineValue {
        match self {
            LineValue::OldYin => LineValue::YoungYang,
            LineValue::OldYang => LineValue::YoungYin,
            other => other,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            LineValue::OldYin => "Old yin",
            LineValue::YoungYang => "Young yang",
            LineValue::YoungYin => "Young yin",
            LineValue::OldYang => "Old yang",
        }
    }

    pub fn from_sum(sum: u8) -> Option<LineValue> {
        match sum {
            6 => Some(LineValue::OldYin),
            7 => Some(LineValue::YoungYang),
            8 => Some(LineValue::YoungYin),
            9 => Some(LineValue::OldYang),
            _ => None,
        }
    }

    pub fn value(self) -> u8 {
        self as u8
    }
}

/// One coin face. Inscribed is yin (2); plain is yang (3).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Coin {
    Inscribed,
    Plain,
}

impl Coin {
    pub fn value(self) -> u8 {
        match self {
            Coin::Inscribed => 2,
            Coin::Plain => 3,
        }
    }
}

/// Six line bits: bit `i` is line `i + 1` (bottom = bit 0), yang = 1.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Bits(pub u8);

impl Bits {
    pub const MASK: u8 = 0b11_1111;

    /// Parse a bottom-line-first string of 1 to 6 characters of `0`/`1`.
    pub fn parse(s: &str) -> Option<Bits> {
        if s.is_empty() || s.len() > 6 {
            return None;
        }
        let mut v = 0u8;
        for (i, c) in s.chars().enumerate() {
            match c {
                '1' => v |= 1 << i,
                '0' => {}
                _ => return None,
            }
        }
        Some(Bits(v))
    }

    /// Render `n` lines, bottom first.
    pub fn to_string_n(self, n: usize) -> String {
        (0..n)
            .map(|i| if self.line(i as u8 + 1) { '1' } else { '0' })
            .collect()
    }

    /// Whether line `position` (1-based, bottom = 1) is yang.
    pub fn line(self, position: u8) -> bool {
        debug_assert!((1..=6).contains(&position));
        self.0 >> (position - 1) & 1 == 1
    }

    /// Lines 1 to 3 as a 3-bit pattern.
    pub fn lower(self) -> u8 {
        self.0 & 0b111
    }

    /// Lines 4 to 6 as a 3-bit pattern.
    pub fn upper(self) -> u8 {
        (self.0 >> 3) & 0b111
    }

    pub fn from_trigrams(lower: u8, upper: u8) -> Bits {
        Bits((lower & 0b111) | (upper & 0b111) << 3)
    }
}

impl<'de> Deserialize<'de> for Bits {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Bits, D::Error> {
        let s = String::deserialize(d)?;
        Bits::parse(&s).ok_or_else(|| serde::de::Error::custom(format!("bad bits {s:?}")))
    }
}

#[cfg(test)]
mod tests;
