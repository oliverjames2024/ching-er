//! Reading scenes (TESTING §3). The clock is frozen at 2027-03-04 09:41 (UTC) so dates are
//! stable, and every scene runs on `Store::Memory`.

use crate::actions;
use crate::clock::Clock;
use crate::state::{Toast, ToastKind, Ui};
use iching::{CastMethod, LineValue, Reading, ReadingId, SeededRandom, Toss, export};

/// 2027-03-04 09:41:00 UTC.
pub const NOW_MS: i64 = 1_804_153_260_000;

pub fn id(n: u32) -> ReadingId {
    ReadingId(format!("{n:032x}"))
}

/// Puts a reading with these line values (6 to 9, bottom first) in the history and opens it.
pub fn add(ui: &mut Ui, n: u32, values: [u8; 6], question: &str, notes: &str) -> ReadingId {
    ui.random_override = Some(Box::new(SeededRandom::new(0xC0FFEE)));
    ui.clock = Clock::fixed(NOW_MS, 0);
    let tosses =
        values.map(|v| Toss::from_value(LineValue::from_sum(v).expect("line value 6..=9")));
    let r = Reading {
        id: id(n),
        created_at_ms: NOW_MS,
        question: question.to_string(),
        method: CastMethod::ThreeCoins,
        tosses,
        notes: notes.to_string(),
    };
    ui.history.readings.push(r);
    actions::open_reading(ui, &id(n));
    id(n)
}

const QUESTION: &str = "Should I take the new job?";
const NOTES: &str = "The second line keeps pulling me back: staying put is not the same as standing still. Ask again after the offer is in writing.";

pub fn two(ui: &mut Ui) {
    add(ui, 3, [7, 6, 8, 6, 7, 8], QUESTION, NOTES);
}

pub fn copied(ui: &mut Ui) {
    two(ui);
    let r = actions::current(ui).expect("open reading");
    let text = export::chat(r, ui.lib, ui.settings.translation, 0);
    ui.last_copied = Some(text);
    ui.toast = Some(Toast {
        id: 1,
        kind: ToastKind::Info,
        text: crate::copy::TOAST_COPIED.to_string(),
        due: f64::INFINITY,
    });
}

/// Reading two with the Judgment's and the second line's commentary open.
pub fn commentary(ui: &mut Ui) {
    use crate::components::commentary::slot;
    two(ui);
    for part in ["judgment", "line/2"] {
        ui.commentary_open.insert(slot("reading", 3, part));
    }
}

pub fn all_open(ui: &mut Ui) {
    two(ui);
    ui.expanded = [true; 2];
}

pub fn none(ui: &mut Ui) {
    add(ui, 1, [8, 8, 7, 8, 7, 7], "", "");
}

pub fn one(ui: &mut Ui) {
    add(
        ui,
        2,
        [7, 8, 8, 6, 7, 8],
        "What does this season ask of me?",
        "",
    );
}

pub fn four(ui: &mut Ui) {
    add(
        ui,
        4,
        [9, 6, 7, 9, 6, 8],
        "How do I mend things with my brother?",
        "",
    );
}

pub fn six_qian(ui: &mut Ui) {
    add(
        ui,
        5,
        [9, 9, 9, 9, 9, 9],
        "Is this the moment to begin?",
        "",
    );
}

/// Several paragraphs, as someone describing a situation would write them.
pub const LONG_QUESTION: &str = "I have two offers and I can\u{2019}t tell which to take.\n\nThe first pays more and the team is strong, but it means travelling most weeks, and I have only just started to feel settled at home. The second is ten minutes from the house, a smaller company and a smaller salary, with real say over what I build.\n\nI keep asking myself what I would regret. What is the situation asking of me?";

pub fn long_question(ui: &mut Ui) {
    add(ui, 3, [7, 6, 8, 6, 7, 8], LONG_QUESTION, NOTES);
}
