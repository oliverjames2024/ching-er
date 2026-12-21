//! Fixture readings for tests and for `examples/samples.rs` (the PDFs under `target/pdf-samples`).

use iching::{CastMethod, Coin, Reading, ReadingId, Toss};

/// 2027-03-04 09:41 UTC.
pub const MS: i64 = 1_804_153_260_000;

/// A reading from the cast values 6 to 9, bottom line first.
pub fn reading(values: [u8; 6], question: &str, notes: &str) -> Reading {
    Reading {
        id: ReadingId("0".repeat(32)),
        created_at_ms: MS,
        question: question.into(),
        method: CastMethod::ThreeCoins,
        tosses: values.map(|v| {
            Toss::from_coins(match v {
                6 => [Coin::Inscribed; 3],
                7 => [Coin::Plain, Coin::Inscribed, Coin::Inscribed],
                8 => [Coin::Plain, Coin::Plain, Coin::Inscribed],
                _ => [Coin::Plain; 3],
            })
        }),
        notes: notes.into(),
    }
}

pub const SHORT: &str = "Should I take the new job?";

pub const LONG: &str = "I have been offered a position in another city, with a better title and \
a somewhat higher salary, but it would mean leaving the team I have worked with for six years and \
moving away from my family.\n\nI keep going back and forth. Part of me feels it is the right moment \
to take a risk; another part says this is exactly the kind of restlessness I should not trust.\n\n\
What is the right way to think about this decision?";

pub const NOTES: &str = "The Image line stayed with me: staying steady in the middle of change.\n\n\
I will talk to my sister this weekend before deciding, and ask for a week's extension.";

/// The sample set: name, values, question, notes.
pub fn all() -> Vec<(&'static str, [u8; 6], &'static str, &'static str)> {
    vec![
        ("k0-none", [7, 8, 8, 7, 7, 8], SHORT, ""),
        ("k1-one", [7, 8, 8, 6, 7, 8], SHORT, ""),
        ("k2-two", [9, 7, 8, 6, 7, 8], SHORT, NOTES),
        ("k3-three", [9, 6, 8, 7, 9, 8], SHORT, ""),
        ("k4-four", [9, 6, 8, 6, 9, 7], SHORT, ""),
        ("k5-five", [9, 6, 6, 6, 9, 7], SHORT, ""),
        ("k6-creative", [9, 9, 9, 9, 9, 9], "", ""),
        ("k6-receptive", [6, 6, 6, 6, 6, 6], SHORT, ""),
        ("long-question", [7, 8, 8, 6, 7, 8], LONG, NOTES),
    ]
}
