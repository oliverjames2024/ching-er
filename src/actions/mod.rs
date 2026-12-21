//! Every state mutation as a plain function (ARCHITECTURE §3). Views only wire handlers to these,
//! so tests call them directly too.

mod nav;
mod reading;
mod settings;

pub use nav::*;
pub use reading::*;
pub use settings::*;

use crate::screens::cast::machine::{Effect, Event, Phase, step};
use crate::state::{Dialog, Route, Ui};
use crate::theme::Motion;
use iching::{CastMethod, LineValue, Toss, toss_three_coins, toss_yarrow};
use rune::machine::Effects;
use rune::{LiveRegion, Tx};

fn timings(ui: &Ui) -> crate::theme::motion::Timings {
    Motion::new(ui.settings.animation).timings(ui.reduced_motion.get())
}

fn run(ui: &mut Ui, tx: &mut Tx, fx: Effects<Effect>) {
    for e in fx {
        match e {
            Effect::WakeAt(t) => tx.wake_at(t),
            Effect::Announce(s) => {
                tx.announce(s.clone(), LiveRegion::Polite);
                ui.last_announced = Some(s);
            }
            Effect::NextToss => toss(ui, tx),
            Effect::Complete => complete_cast(ui, tx),
        }
    }
}

fn feed(ui: &mut Ui, tx: &mut Tx, ev: Event) {
    let tm = timings(ui);
    let fx = step(&mut ui.seq, &mut ui.cast, ev, &tm);
    run(ui, tx, fx);
}

/// A pressed button goes disabled while its work runs, and Rune would hand the focus to the
/// question field (so keys like 6 to 9 and Space would type). Park it on the page instead.
fn park_focus(tx: &mut Tx) {
    tx.focus("cast/page", false);
}

/// Draws one toss now, at this moment (never ahead of time), and starts it flying.
pub fn toss(ui: &mut Ui, tx: &mut Tx) {
    if !ui.cast.can_toss() {
        return;
    }
    if tx.focused().is_some_and(|k| k.starts_with("cast/")) {
        park_focus(tx);
    }
    let drawn = match ui.cast.method() {
        CastMethod::ThreeCoins => toss_three_coins(&mut ui.random()),
        CastMethod::YarrowOdds => toss_yarrow(&mut ui.random()),
        CastMethod::Manual => return,
    };
    match drawn {
        Ok(toss) => feed(
            ui,
            tx,
            Event::Toss {
                now: tx.clock(),
                toss,
            },
        ),
        Err(e) => {
            ui.cast.auto = false;
            ui.cast.random_error = Some(e.to_string());
        }
    }
}

/// Tosses every remaining line in sequence at the quicker pace.
pub fn toss_all(ui: &mut Ui, tx: &mut Tx) {
    if ui.cast.can_toss() {
        park_focus(tx);
    }
    feed(ui, tx, Event::TossAll);
}

/// Poll hook: feeds the cast machine's timer back in when it comes due, and runs the reading
/// screen's timers (notes autosave, toasts). Returns true when state moved.
pub fn poll(ui: &mut Ui, now: f64, tx: &mut Tx) -> bool {
    let cast = poll_cast(ui, now, tx);
    poll_timers(ui, now, tx) | cast
}

fn poll_cast(ui: &mut Ui, now: f64, tx: &mut Tx) -> bool {
    match ui.cast.phase.next_wake() {
        Some((attempt, at)) if now >= at => {
            feed(ui, tx, Event::Due { attempt, now });
            true
        }
        Some((_, at)) => {
            tx.wake_at(at);
            false
        }
        None => false,
    }
}

pub fn request_start_over(ui: &mut Ui) {
    if !ui.cast.partial.is_empty() {
        ui.dialog = Some(Dialog::ConfirmStartOver);
    }
}

pub fn cancel_dialog(ui: &mut Ui) {
    ui.dialog = None;
}

pub fn start_over(ui: &mut Ui, tx: &mut Tx) {
    ui.dialog = None;
    feed(ui, tx, Event::StartOver);
}

pub fn set_method(ui: &mut Ui, method: CastMethod) {
    if ui.cast.phase == Phase::Ready && ui.cast.partial.set_method(method).is_ok() {
        ui.cast.manual = [None; 3];
    }
}

/// Manual entry: click coin `i` to cycle its face.
pub fn toggle_manual_coin(ui: &mut Ui, i: usize) {
    if ui.cast.can_add() && i < 3 {
        ui.cast.cycle_manual(i);
    }
}

/// Manual entry: add the line made by the three set coins.
pub fn add_line(ui: &mut Ui, tx: &mut Tx) {
    if !ui.cast.can_add() {
        return;
    }
    if let Some(toss) = ui.cast.manual_toss() {
        park_focus(tx);
        feed(
            ui,
            tx,
            Event::Add {
                now: tx.clock(),
                toss,
            },
        );
    }
}

/// Manual entry: the keys 6, 7, 8, 9 add that line directly.
pub fn add_value(ui: &mut Ui, tx: &mut Tx, value: u8) {
    if !ui.cast.can_add() {
        return;
    }
    if let Some(v) = LineValue::from_sum(value) {
        feed(
            ui,
            tx,
            Event::Add {
                now: tx.clock(),
                toss: Toss::from_value(v),
            },
        );
    }
}

/// The sixth line has landed and the hold has elapsed: build the reading, keep it, open it.
pub fn complete_cast(ui: &mut Ui, _tx: &mut Tx) {
    let id = match iching::new_id(&mut ui.random()) {
        Ok(id) => id,
        Err(e) => {
            ui.cast.random_error = Some(e.to_string());
            return;
        }
    };
    let question = ui.cast.question.text.clone();
    let Some(reading) = ui
        .cast
        .partial
        .finish(id.clone(), ui.clock.now_ms(), &question)
    else {
        return;
    };
    ui.history.readings.push(reading);
    ui.cast = crate::screens::cast::machine::CastScreen::new(ui.settings.method);
    crate::store::schedule_save(ui);
    open_reading(ui, &id);
}

/// "Try again" on the randomness notice: forget the error, and if the cast was complete (the id
/// draw failed at the end) retry finishing it.
pub fn retry_random(ui: &mut Ui, tx: &mut Tx) {
    ui.cast.random_error = None;
    if ui.cast.partial.is_complete() {
        complete_cast(ui, tx);
    }
}

/// "New reading": back to the cast screen, which resumes a cast under way.
pub fn new_reading(ui: &mut Ui) {
    commit_notes(ui);
    ui.route = Route::Cast;
}
