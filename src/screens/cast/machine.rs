//! The pure cast state machine (ARCHITECTURE §4). No Rune runtime: `step` mutates the screen and
//! returns effects for the caller (`actions.rs`) to carry out.

use crate::components::coin::next_angle;
use crate::copy;
use crate::theme::motion::Timings;
use iching::{CastMethod, Coin, PartialCast, Toss};
use rune::TextEdit;
use rune::machine::{Attempt, Effects, Seq};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Phase {
    /// Waiting for a toss.
    Ready,
    /// Coins in the air. The result is already drawn; the animation lands on it.
    Flipping {
        attempt: Attempt,
        due: f64,
        /// When the coins start to come down (`None` once they have, or without a jump).
        fall_at: Option<f64>,
        toss: Toss,
    },
    /// Chip shown and the line drawing; a brief beat before the next toss.
    Settling {
        attempt: Attempt,
        due: f64,
        /// When the landing pulse ends (`None` once it has).
        release_at: Option<f64>,
    },
    /// All six lines are down; a pause before the reading opens.
    Holding {
        attempt: Attempt,
        due: f64,
        release_at: Option<f64>,
    },
}

impl Phase {
    /// The next moment `Due` has something to do, with the attempt to send.
    pub fn next_wake(&self) -> Option<(Attempt, f64)> {
        match *self {
            Phase::Ready => None,
            Phase::Flipping {
                attempt,
                due,
                fall_at,
                ..
            } => Some((attempt, fall_at.unwrap_or(due))),
            Phase::Settling {
                attempt,
                due,
                release_at,
            } => Some((attempt, release_at.unwrap_or(due))),
            Phase::Holding {
                attempt,
                due,
                release_at,
            } => Some((attempt, release_at.unwrap_or(due))),
        }
    }
}

pub struct CastScreen {
    pub phase: Phase,
    pub partial: PartialCast,
    /// The latest landed toss: drives the chip.
    pub last: Option<Toss>,
    /// "Toss all" in progress.
    pub auto: bool,
    pub question: TextEdit,
    /// Manual entry: the three coins as set so far.
    pub manual: [Option<Coin>; 3],
    pub random_error: Option<String>,
    /// Cumulative rotation of each coin about Y (a multiple of PI).
    pub angles: [f32; 3],
    /// The face each coin shows (or is flying to).
    pub faces: [Coin; 3],
    /// Coins (or the yarrow bundle) are in the air.
    pub air: bool,
    /// Landing pulse.
    pub pulse: bool,
}

#[derive(Clone, Copy, Debug)]
pub enum Event {
    /// A drawn toss starts flying.
    Toss {
        now: f64,
        toss: Toss,
    },
    /// A toss entered by hand (manual entry): no flight.
    Add {
        now: f64,
        toss: Toss,
    },
    TossAll,
    Due {
        attempt: Attempt,
        now: f64,
    },
    StartOver,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Effect {
    WakeAt(f64),
    Announce(String),
    /// "Toss all": draw the next toss now.
    NextToss,
    Complete,
}

impl CastScreen {
    pub fn new(method: CastMethod) -> CastScreen {
        CastScreen {
            phase: Phase::Ready,
            partial: PartialCast::new(method),
            last: None,
            auto: false,
            question: TextEdit::default(),
            manual: [None; 3],
            random_error: None,
            angles: [0.0; 3],
            faces: [Coin::Plain; 3],
            air: false,
            pulse: false,
        }
    }

    pub fn method(&self) -> CastMethod {
        self.partial.method()
    }

    /// A drawn toss may start (not for manual entry).
    pub fn can_toss(&self) -> bool {
        self.phase == Phase::Ready
            && !self.partial.is_complete()
            && self.method() != CastMethod::Manual
            && self.random_error.is_none()
    }

    pub fn can_add(&self) -> bool {
        self.phase == Phase::Ready
            && !self.partial.is_complete()
            && self.method() == CastMethod::Manual
    }

    /// Coins in flight or landing (the chip is hidden while they are in the air).
    pub fn in_flight(&self) -> bool {
        matches!(self.phase, Phase::Flipping { .. })
    }

    /// The three manual coins as a toss, once all are set.
    pub fn manual_toss(&self) -> Option<Toss> {
        Some(Toss::from_coins([
            self.manual[0]?,
            self.manual[1]?,
            self.manual[2]?,
        ]))
    }

    /// Records a landed toss without any timing (scenes, and the landing itself).
    pub fn place(&mut self, toss: Toss) {
        if self.partial.add(toss).is_ok() {
            self.last = Some(toss);
        }
    }

    /// Sets a manual coin to the next face (unset, inscribed, plain, inscribed, ...), turning it.
    pub fn cycle_manual(&mut self, i: usize) {
        let next = match self.manual[i] {
            None | Some(Coin::Plain) => Coin::Inscribed,
            Some(Coin::Inscribed) => Coin::Plain,
        };
        self.manual[i] = Some(next);
        self.angles[i] = next_angle(self.angles[i], next, 0);
        self.faces[i] = next;
    }
}

/// Cosmetic variety only (RANDOMNESS §3): a hash of the toss, the line and the coin picks the
/// number of half-turn pairs. It never touches the outcome.
fn spin_pairs(toss: &Toss, line: usize, coin: usize, range: (u32, u32)) -> u32 {
    let mut z = (toss.value.value() as u64) << 16 | (line as u64) << 8 | coin as u64;
    z = z.wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^= z >> 31;
    range.0 + (z % (range.1 - range.0 + 1) as u64) as u32
}

/// One transition. Stale `Due`s (a different attempt) change nothing.
pub fn step(seq: &mut Seq, s: &mut CastScreen, ev: Event, tm: &Timings) -> Effects<Effect> {
    match ev {
        Event::Toss { now, toss } => {
            if s.phase != Phase::Ready || s.partial.is_complete() {
                return Effects::none();
            }
            let t = tm.pick(s.auto);
            if let Some(coins) = toss.coins {
                for (i, face) in coins.iter().enumerate() {
                    let pairs = spin_pairs(&toss, s.partial.len(), i, t.spins);
                    s.angles[i] = next_angle(s.angles[i], *face, pairs);
                    s.faces[i] = *face;
                }
            }
            s.air = t.jump;
            s.pulse = false;
            let (attempt, due) = (seq.next(), now + t.landing);
            let fall_at = t.jump.then_some(now + t.fall_at);
            s.phase = Phase::Flipping {
                attempt,
                due,
                fall_at,
                toss,
            };
            Effects::one(Effect::WakeAt(fall_at.unwrap_or(due)))
        }
        Event::Add { now, toss } => {
            if s.phase != Phase::Ready || s.partial.is_complete() {
                return Effects::none();
            }
            s.auto = false;
            let mut fx = Effects::none();
            land(seq, s, toss, now, tm, &mut fx);
            fx
        }
        Event::TossAll => {
            if !s.can_toss() {
                return Effects::none();
            }
            s.auto = true;
            Effects::one(Effect::NextToss)
        }
        Event::Due { attempt, now } => due(seq, s, attempt, now, tm),
        Event::StartOver => {
            let method = s.method();
            s.phase = Phase::Ready;
            s.partial = PartialCast::new(method);
            s.last = None;
            s.auto = false;
            s.manual = [None; 3];
            s.air = false;
            s.pulse = false;
            for i in 0..3 {
                s.angles[i] = next_angle(s.angles[i], Coin::Plain, 0);
                s.faces[i] = Coin::Plain;
            }
            Effects::none()
        }
    }
}

/// The last coin has landed (or the toss was entered by hand): the line goes down.
fn land(
    seq: &mut Seq,
    s: &mut CastScreen,
    toss: Toss,
    now: f64,
    tm: &Timings,
    fx: &mut Effects<Effect>,
) {
    let t = tm.pick(s.auto);
    s.air = false;
    s.pulse = true;
    s.place(toss);
    fx.push(Effect::Announce(copy::chip_text(&toss, s.method())));
    let attempt = seq.next();
    if s.partial.is_complete() {
        s.auto = false;
        let (due, release_at) = (now + t.hold, now + t.pulse);
        s.phase = Phase::Holding {
            attempt,
            due,
            release_at: Some(release_at),
        };
        fx.push(Effect::WakeAt(release_at));
    } else {
        let (due, release_at) = (now + t.settle, now + t.pulse);
        s.phase = Phase::Settling {
            attempt,
            due,
            release_at: Some(release_at),
        };
        fx.push(Effect::WakeAt(release_at));
    }
}

fn due(
    seq: &mut Seq,
    s: &mut CastScreen,
    attempt: Attempt,
    now: f64,
    tm: &Timings,
) -> Effects<Effect> {
    let mut fx = Effects::none();
    match s.phase {
        Phase::Flipping {
            attempt: a,
            due,
            fall_at,
            toss,
        } if a == attempt => {
            if fall_at.is_some_and(|f| now >= f) {
                s.air = false;
                s.phase = Phase::Flipping {
                    attempt: a,
                    due,
                    fall_at: None,
                    toss,
                };
            }
            if now >= due {
                land(seq, s, toss, now, tm, &mut fx);
            } else {
                fx.push(Effect::WakeAt(due));
            }
        }
        Phase::Settling {
            attempt: a,
            due,
            release_at,
        } if a == attempt => {
            if release_at.is_some_and(|r| now >= r) {
                s.pulse = false;
            }
            if now >= due {
                s.phase = Phase::Ready;
                s.manual = [None; 3];
                if s.auto {
                    fx.push(Effect::NextToss);
                }
            } else {
                let release_at = release_at.filter(|r| now < *r);
                s.phase = Phase::Settling {
                    attempt: a,
                    due,
                    release_at,
                };
                fx.push(Effect::WakeAt(release_at.unwrap_or(due)));
            }
        }
        Phase::Holding {
            attempt: a,
            due,
            release_at,
        } if a == attempt => {
            if release_at.is_some_and(|r| now >= r) {
                s.pulse = false;
            }
            if now >= due {
                s.phase = Phase::Ready;
                fx.push(Effect::Complete);
            } else {
                let release_at = release_at.filter(|r| now < *r);
                s.phase = Phase::Holding {
                    attempt: a,
                    due,
                    release_at,
                };
                fx.push(Effect::WakeAt(release_at.unwrap_or(due)));
            }
        }
        _ => {}
    }
    fx
}

#[cfg(test)]
mod tests;
