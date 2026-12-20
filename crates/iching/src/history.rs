//! The history file schema (pure; no I/O).

use crate::cast::{CastMethod, Toss};
use crate::line::{Coin, LineValue};
use crate::reading::{Reading, ReadingId};
use serde::{Deserialize, Serialize};
use std::fmt;

pub const SCHEMA: u32 = 1;

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct HistoryFile {
    pub readings: Vec<Reading>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HistoryError {
    Empty,
    Malformed(String),
    UnsupportedSchema(u64),
    Invalid(String),
}

impl fmt::Display for HistoryError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            HistoryError::Empty => f.write_str("the history file is empty"),
            HistoryError::Malformed(e) => write!(f, "the history file is malformed: {e}"),
            HistoryError::UnsupportedSchema(s) => write!(f, "unsupported history schema {s}"),
            HistoryError::Invalid(e) => write!(f, "invalid reading: {e}"),
        }
    }
}

impl std::error::Error for HistoryError {}

#[derive(Serialize, Deserialize)]
struct FileDto {
    schema: u32,
    readings: Vec<ReadingDto>,
}

#[derive(Serialize, Deserialize)]
struct ReadingDto {
    id: String,
    created_at_ms: i64,
    question: String,
    method: CastMethod,
    lines: Vec<u8>,
    /// Null when no line has coins; otherwise six entries, each a coin triple or null.
    coins: Option<Vec<Option<[Coin; 3]>>>,
    #[serde(default)]
    notes: String,
}

impl From<&Reading> for ReadingDto {
    fn from(r: &Reading) -> Self {
        let any_coins = r.tosses.iter().any(|t| t.coins.is_some());
        ReadingDto {
            id: r.id.0.clone(),
            created_at_ms: r.created_at_ms,
            question: r.question.clone(),
            method: r.method,
            lines: r.values().to_vec(),
            coins: any_coins.then(|| r.tosses.iter().map(|t| t.coins).collect()),
            notes: r.notes.clone(),
        }
    }
}

impl ReadingDto {
    fn into_reading(self) -> Result<Reading, HistoryError> {
        let bad = |m: &str| HistoryError::Invalid(format!("{}: {m}", self.id));
        if self.id.len() != 32 || !self.id.chars().all(|c| matches!(c, '0'..='9' | 'a'..='f')) {
            return Err(bad("id must be 32 lowercase hex characters"));
        }
        if self.lines.len() != 6 {
            return Err(bad("expected six lines"));
        }
        let coins = match &self.coins {
            None => vec![None; 6],
            Some(c) if c.len() == 6 => c.clone(),
            Some(_) => return Err(bad("expected six coin entries")),
        };
        let mut tosses = Vec::with_capacity(6);
        for (&v, coins) in self.lines.iter().zip(coins) {
            let value = LineValue::from_sum(v).ok_or_else(|| bad("line values are 6 to 9"))?;
            if let Some(c) = coins
                && c.iter().map(|c| c.value()).sum::<u8>() != v
            {
                return Err(bad("coins disagree with the line value"));
            }
            tosses.push(Toss { value, coins });
        }
        let tosses: [Toss; 6] = tosses.try_into().map_err(|_| bad("expected six lines"))?;
        Ok(Reading {
            id: ReadingId(self.id),
            created_at_ms: self.created_at_ms,
            question: self.question,
            method: self.method,
            tosses,
            notes: self.notes,
        })
    }
}

/// Parse a history file. Never panics; an unknown schema is an error.
pub fn parse(s: &str) -> Result<HistoryFile, HistoryError> {
    if s.trim().is_empty() {
        return Err(HistoryError::Empty);
    }
    let value: serde_json::Value =
        serde_json::from_str(s).map_err(|e| HistoryError::Malformed(e.to_string()))?;
    match value.get("schema").and_then(|v| v.as_u64()) {
        Some(1) => {}
        Some(other) => return Err(HistoryError::UnsupportedSchema(other)),
        None => return Err(HistoryError::Malformed("missing schema".into())),
    }
    let dto: FileDto =
        serde_json::from_value(value).map_err(|e| HistoryError::Malformed(e.to_string()))?;
    let readings = dto
        .readings
        .into_iter()
        .map(ReadingDto::into_reading)
        .collect::<Result<_, _>>()?;
    Ok(HistoryFile { readings })
}

pub fn serialize(file: &HistoryFile) -> String {
    let dto = FileDto {
        schema: SCHEMA,
        readings: file.readings.iter().map(ReadingDto::from).collect(),
    };
    serde_json::to_string_pretty(&dto).expect("history serialises")
}

impl HistoryFile {
    pub fn parse(s: &str) -> Result<HistoryFile, HistoryError> {
        parse(s)
    }

    pub fn serialize(&self) -> String {
        serialize(self)
    }
}

#[cfg(test)]
mod tests;
