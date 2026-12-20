//! The random source (RANDOMNESS.md). Production uses only [`OsRandom`].

use crate::cast::Toss;
use crate::line::{Coin, LineValue};
use crate::reading::ReadingId;
use std::fmt;

pub trait RandomSource {
    /// Fill `buf` with uniformly random bytes.
    fn fill(&mut self, buf: &mut [u8]) -> Result<(), RandomError>;
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RandomError(pub String);

impl fmt::Display for RandomError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "system randomness is unavailable: {}", self.0)
    }
}

impl std::error::Error for RandomError {}

/// The OS CSPRNG via `getrandom`. Stateless: every call goes to the OS.
pub struct OsRandom;

impl RandomSource for OsRandom {
    fn fill(&mut self, buf: &mut [u8]) -> Result<(), RandomError> {
        getrandom::fill(buf).map_err(|e| RandomError(e.to_string()))
    }
}

/// SplitMix64, for tests and headless scenes only. Deterministic from `seed`.
#[doc = "Never use for real casts."]
pub struct SeededRandom {
    state: u64,
}

impl SeededRandom {
    pub fn new(seed: u64) -> Self {
        SeededRandom { state: seed }
    }

    fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
}

impl RandomSource for SeededRandom {
    fn fill(&mut self, buf: &mut [u8]) -> Result<(), RandomError> {
        for chunk in buf.chunks_mut(8) {
            let bytes = self.next_u64().to_le_bytes();
            chunk.copy_from_slice(&bytes[..chunk.len()]);
        }
        Ok(())
    }
}

fn draw_byte(src: &mut impl RandomSource) -> Result<u8, RandomError> {
    let mut b = [0u8; 1];
    src.fill(&mut b)?;
    Ok(b[0])
}

/// Map a byte to a three-coin toss: low three bits, one per coin (1 = Plain, 0 = Inscribed).
pub fn three_coins_from_byte(byte: u8) -> Toss {
    let coin = |i: u8| {
        if byte >> i & 1 == 1 {
            Coin::Plain
        } else {
            Coin::Inscribed
        }
    };
    Toss::from_coins([coin(0), coin(1), coin(2)])
}

/// Map a byte to a yarrow-odds line: low 4 bits `r`; 0 is 6, 1..=5 is 7, 6..=12 is 8, 13..=15 is 9.
pub fn yarrow_from_byte(byte: u8) -> Toss {
    let value = match byte & 0x0F {
        0 => LineValue::OldYin,
        1..=5 => LineValue::YoungYang,
        6..=12 => LineValue::YoungYin,
        _ => LineValue::OldYang,
    };
    Toss::from_value(value)
}

/// One toss of three coins. Draws exactly one fresh byte.
pub fn toss_three_coins(src: &mut impl RandomSource) -> Result<Toss, RandomError> {
    Ok(three_coins_from_byte(draw_byte(src)?))
}

/// One yarrow-odds toss. Draws exactly one fresh byte.
pub fn toss_yarrow(src: &mut impl RandomSource) -> Result<Toss, RandomError> {
    Ok(yarrow_from_byte(draw_byte(src)?))
}

/// A random reading id: 16 fresh bytes as lowercase hex.
pub fn new_id(src: &mut impl RandomSource) -> Result<ReadingId, RandomError> {
    let mut b = [0u8; 16];
    src.fill(&mut b)?;
    Ok(ReadingId(b.iter().map(|x| format!("{x:02x}")).collect()))
}

#[cfg(test)]
mod tests;
