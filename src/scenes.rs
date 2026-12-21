//! Headless fixture scenes (TESTING §3).

pub mod history;
pub mod reading;

use crate::state::{Dialog, Ui};
use iching::{CastMethod, SeededRandom, Toss};

/// Every named scene: deterministic, `Store::Memory`, seeded randomness.
pub type Scene = (&'static str, fn(&mut Ui));

pub const SCENES: &[Scene] = &[
    ("cast-empty", |ui| seed(ui)),
    ("cast-three", |ui| {
        history::backdrop(ui);
        ui.cast.question.replace_text("Should I take the new job?");
        place(
            ui,
            &[
                (true, false, false),
                (false, false, false),
                (true, true, false),
            ],
        );
    }),
    ("cast-long-question", |ui| {
        history::backdrop(ui);
        ui.cast.question.replace_text(reading::LONG_QUESTION);
    }),
    ("cast-manual", |ui| {
        history::backdrop(ui);
        method(ui, CastMethod::Manual);
        place(ui, &[(false, true, true)]);
        ui.cast.cycle_manual(0);
        ui.cast.cycle_manual(0);
        ui.cast.cycle_manual(1);
    }),
    ("cast-yarrow", |ui| {
        history::backdrop(ui);
        method(ui, CastMethod::YarrowOdds);
        for v in [iching::LineValue::OldYang, iching::LineValue::YoungYin] {
            ui.cast.place(Toss::from_value(v));
        }
    }),
    ("cast-random-error", |ui| {
        history::backdrop(ui);
        ui.cast.random_error = Some(iching::RandomError("getentropy failed".into()).to_string());
    }),
    ("reading-none", |ui| {
        history::backdrop(ui);
        reading::none(ui);
    }),
    ("reading-one", |ui| {
        history::backdrop(ui);
        reading::one(ui);
    }),
    ("reading-two", |ui| {
        history::backdrop(ui);
        reading::two(ui);
    }),
    ("reading-four", |ui| {
        history::backdrop(ui);
        reading::four(ui);
    }),
    ("reading-six-qian", |ui| {
        history::backdrop(ui);
        reading::six_qian(ui);
    }),
    ("reading-copied", |ui| {
        history::backdrop(ui);
        reading::copied(ui);
    }),
    ("reading-open", |ui| {
        history::backdrop(ui);
        reading::all_open(ui);
    }),
    ("reading-commentary", |ui| {
        history::backdrop(ui);
        reading::commentary(ui);
    }),
    ("reading-long-question", |ui| {
        history::backdrop(ui);
        reading::long_question(ui);
    }),
    ("reading-legge", |ui| {
        history::backdrop(ui);
        ui.settings.translation = iching::Translation::Legge;
        reading::two(ui);
    }),
    ("hexagram-commentary", |ui| {
        history::hexagram_3(ui);
        ui.commentary_open
            .insert(crate::components::commentary::slot(
                "hexagram", 3, "judgment",
            ));
    }),
    ("hexagram-legge", |ui| {
        ui.settings.translation = iching::Translation::Legge;
        history::hexagram_3(ui);
    }),
    ("history-many", history::many),
    ("library", history::library),
    ("library-matrix", history::library_matrix),
    ("library-search", history::library_search),
    ("hexagram-3", history::hexagram_3),
    ("settings", |ui| {
        history::backdrop(ui);
        reading::two(ui);
        ui.dialog = Some(Dialog::Settings);
    }),
    ("about", |ui| {
        history::backdrop(ui);
        reading::two(ui);
        ui.dialog = Some(Dialog::About);
    }),
];

fn seed(ui: &mut Ui) {
    ui.random_override = Some(Box::new(SeededRandom::new(0xC0FFEE)));
}

fn method(ui: &mut Ui, m: CastMethod) {
    ui.settings.method = m;
    ui.cast = crate::screens::cast::machine::CastScreen::new(m);
}

/// Lands tosses straight into the cast, each as three coins: `true` is plain (3).
fn place(ui: &mut Ui, tosses: &[(bool, bool, bool)]) {
    use iching::Coin::{Inscribed, Plain};
    let face = |p: bool| if p { Plain } else { Inscribed };
    for (i, (a, b, c)) in tosses.iter().enumerate() {
        let coins = [face(*a), face(*b), face(*c)];
        let toss = Toss::from_coins(coins);
        ui.cast.place(toss);
        for (j, f) in coins.iter().enumerate() {
            ui.cast.angles[j] =
                crate::components::coin::next_angle(ui.cast.angles[j], *f, i as u32);
            ui.cast.faces[j] = *f;
        }
    }
}
