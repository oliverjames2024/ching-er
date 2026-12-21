//! History fixtures: the sidebar's content in the scenes. The clock is frozen at 2027-03-04
//! 09:41 (a Thursday), so the date groups are stable.

use super::reading::NOW_MS;
use crate::actions;
use crate::clock::Clock;
use crate::state::{LibraryMode, Route, Ui};
use iching::{CastMethod, LineValue, Reading, SeededRandom, Toss};

const HOUR_MS: i64 = 3_600_000;

/// One reading made `hours` before the frozen "now".
fn put(ui: &mut Ui, n: u32, hours: i64, values: [u8; 6], question: &str) {
    let tosses =
        values.map(|v| Toss::from_value(LineValue::from_sum(v).expect("line value 6..=9")));
    ui.history.readings.push(Reading {
        id: super::reading::id(n),
        created_at_ms: NOW_MS - hours * HOUR_MS,
        question: question.to_string(),
        method: CastMethod::ThreeCoins,
        tosses,
        notes: String::new(),
    });
}

fn freeze(ui: &mut Ui) {
    ui.random_override = Some(Box::new(SeededRandom::new(0xC0FFEE)));
    ui.clock = Clock::fixed(NOW_MS, 0);
}

/// Seven older readings (yesterday and before) for scenes that are about something else, so
/// the sidebar looks lived in. The scene's own reading, made "now", lands above them.
pub fn backdrop(ui: &mut Ui) {
    freeze(ui);
    put(
        ui,
        101,
        15,
        [8, 7, 8, 8, 7, 9],
        "Where should I put my energy this month?",
    );
    put(ui, 102, 40, [7, 7, 8, 7, 8, 8], "");
    put(ui, 103, 100, [9, 8, 8, 7, 8, 8], "Is it time to forgive?");
    put(ui, 104, 150, [8, 8, 7, 6, 8, 8], "Should I move?");
    put(
        ui,
        105,
        260,
        [7, 8, 7, 7, 8, 7],
        "What am I not seeing about the project?",
    );
    put(ui, 106, 700, [6, 8, 8, 7, 7, 8], "");
    put(
        ui,
        107,
        1300,
        [7, 9, 7, 8, 8, 7],
        "A conversation with my sister",
    );
}

/// 14 readings across every date group, the 9 March one open (SPEC §2.1, TESTING §3).
pub fn many(ui: &mut Ui) {
    freeze(ui);
    put(ui, 1, 70, [7, 8, 8, 6, 7, 8], "Is it time to forgive?");
    put(
        ui,
        2,
        53,
        [7, 7, 8, 8, 9, 8],
        "Should I accept the offer in Lisbon?",
    );
    put(
        ui,
        3,
        1300,
        [9, 8, 8, 7, 8, 8],
        "A conversation with my sister",
    );
    put(ui, 4, 1000, [8, 7, 8, 7, 8, 8], "");
    put(
        ui,
        5,
        700,
        [6, 8, 8, 7, 7, 8],
        "What does this season ask of me?",
    );
    put(
        ui,
        6,
        430,
        [7, 7, 7, 8, 8, 8],
        "Can I trust this partnership?",
    );
    put(
        ui,
        7,
        168,
        [8, 8, 7, 9, 8, 7],
        "What am I not seeing about the project?",
    );
    put(ui, 8, 132, [7, 8, 6, 7, 7, 8], "");
    put(ui, 9, 96, [8, 7, 8, 8, 7, 8], "Should I move?");
    put(
        ui,
        10,
        36,
        [6, 6, 8, 7, 7, 7],
        "How do I mend things with my brother?",
    );
    put(
        ui,
        11,
        19,
        [7, 8, 8, 7, 7, 9],
        "Where should I put my energy this month?",
    );
    put(ui, 12, 12, [8, 8, 8, 8, 7, 8], "");
    put(
        ui,
        13,
        3,
        [7, 8, 7, 7, 8, 8],
        "What should I ask for in the new role?",
    );
    put(
        ui,
        14,
        1,
        [9, 7, 8, 8, 6, 7],
        "Is this the right week to speak up?",
    );
    actions::open_reading(ui, &super::reading::id(11));
}

pub fn library(ui: &mut Ui) {
    backdrop(ui);
    ui.route = Route::Library;
}

pub fn library_matrix(ui: &mut Ui) {
    library(ui);
    ui.library_mode = LibraryMode::Matrix;
}

pub fn library_search(ui: &mut Ui) {
    library(ui);
    ui.search.library.replace_text("kun");
}

pub fn hexagram_3(ui: &mut Ui) {
    backdrop(ui);
    ui.back = Some(Route::Library);
    ui.route = Route::Hexagram(3);
}
