//! Casting methods, toss records and the cast in progress.

use crate::line::{Coin, LineValue};
use crate::reading::{Reading, ReadingId};
use serde::{Deserialize, Serialize};
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CastMethod {
    ThreeCoins,
    YarrowOdds,
    Manual,
}

/// One cast line. `coins` is `Some` for coin-based tosses (including manual coin entry).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Toss {
    pub value: LineValue,
    pub coins: Option<[Coin; 3]>,
}

impl Toss {
    pub fn from_coins(coins: [Coin; 3]) -> Toss {
        let sum: u8 = coins.iter().map(|c| c.value()).sum();
        let value = LineValue::from_sum(sum).expect("three coins always sum to 6..=9");
        Toss {
            value,
            coins: Some(coins),
        }
    }

    pub fn from_value(value: LineValue) -> Toss {
        Toss { value, coins: None }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CastError {
    /// Six tosses are already down.
    Full,
    /// The method can't change once a line is down.
    MethodLocked,
}

impl fmt::Display for CastError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CastError::Full => f.write_str("the cast already has six lines"),
            CastError::MethodLocked => f.write_str("the method can't change after the first line"),
        }
    }
}

impl std::error::Error for CastError {}

/// A cast in progress (0 to 6 tosses).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PartialCast {
    method: CastMethod,
    tosses: Vec<Toss>,
}

impl PartialCast {
    pub fn new(method: CastMethod) -> Self {
        PartialCast {
            method,
            tosses: Vec::with_capacity(6),
        }
    }

    pub fn method(&self) -> CastMethod {
        self.method
    }

    pub fn tosses(&self) -> &[Toss] {
        &self.tosses
    }

    pub fn len(&self) -> usize {
        self.tosses.len()
    }

    pub fn is_empty(&self) -> bool {
        self.tosses.is_empty()
    }

    pub fn is_complete(&self) -> bool {
        self.tosses.len() == 6
    }

    /// Add the next line. Fails with `Full` on the seventh.
    pub fn add(&mut self, toss: Toss) -> Result<(), CastError> {
        if self.is_complete() {
            return Err(CastError::Full);
        }
        self.tosses.push(toss);
        Ok(())
    }

    /// Change the method; allowed only while no line is down.
    pub fn set_method(&mut self, method: CastMethod) -> Result<(), CastError> {
        if !self.tosses.is_empty() && method != self.method {
            return Err(CastError::MethodLocked);
        }
        self.method = method;
        Ok(())
    }

    /// The finished reading, once six tosses are down.
    pub fn finish(&self, id: ReadingId, created_at_ms: i64, question: &str) -> Option<Reading> {
        let tosses: [Toss; 6] = self.tosses.as_slice().try_into().ok()?;
        Some(Reading {
            id,
            created_at_ms,
            question: question.to_string(),
            method: self.method,
            tosses,
            notes: String::new(),
        })
    }
}

#[cfg(test)]
mod tests;
