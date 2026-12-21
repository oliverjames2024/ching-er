//! Springs (DESIGN §6). The only place `Spring::new` appears.

use crate::state::AnimationSpeed;
use rune::{Anim, AnimExt, Beat, Curve, Easing, Sequence, Spring};
use std::sync::Mutex;

/// Rising half of a hop: `y = 2s - s^2`, the exact parabola (a cubic Bezier whose x control
/// points are evenly spaced is linear in x), so the coin leaves fast and reaches the top at rest.
const HOP_RISE: Easing = Easing::cubic(1.0 / 3.0, 2.0 / 3.0, 2.0 / 3.0, 1.0);
/// Falling half: `y = s^2`, gravity from rest at the top to full speed at the table.
const HOP_FALL: Easing = Easing::cubic(1.0 / 3.0, 0.0, 2.0 / 3.0, 1.0 / 3.0);
/// Spin: fast off the hand, slowing into the landing face. It never lingers edge-on.
const SPIN: Easing = Easing::cubic(0.2, 0.55, 0.35, 1.0);
/// A flip entered by hand (manual coins).
const FLIP_SECS: f32 = 0.28;

type HopKey = [u32; 3];
/// `Sequence` wants `'static` beats; each distinct hop is built once and kept (a handful at most:
/// three heights, two paces, a few animation speeds).
static HOPS: Mutex<Vec<(HopKey, &'static [Beat])>> = Mutex::new(Vec::new());

/// Durations (seconds) that drive the cast state machine. Spring durations are the same numbers.
#[derive(Clone, Copy, Debug)]
pub struct Timing {
    /// Toss pressed until the last coin has landed (one flight plus the longest start delay).
    pub landing: f64,
    /// One coin's time in the air (seconds): the length of its hop and of its spin.
    pub flight: f32,
    /// Start delay of each coin (seconds), so the three never move in lockstep.
    pub delays: [f32; 3],
    /// Landing pulse: how long the coins stay enlarged.
    pub pulse: f64,
    /// Landing until the next toss is allowed.
    pub settle: f64,
    /// Sixth line landed until navigation (M-complete-hold).
    pub hold: f64,
    /// Half-turn pairs per coin, inclusive range.
    pub spins: (u32, u32),
    /// Coins jump (false under Reduce Motion).
    pub jump: bool,
}

/// Normal and "Toss all" timings.
#[derive(Clone, Copy, Debug)]
pub struct Timings {
    pub normal: Timing,
    pub fast: Timing,
}

impl Timings {
    pub fn pick(&self, fast: bool) -> &Timing {
        if fast { &self.fast } else { &self.normal }
    }
}

/// All springs, with durations already divided by the animation speed factor.
#[derive(Clone, Copy, Debug)]
pub struct Motion {
    pub quick: Spring,
    pub smooth: Spring,
    pub bouncy: Spring,
    pub line_draw: Spring,
    pub matched: Spring,
    pub calm: Spring,
    /// Route content leaving: a quick fade (M-route).
    pub route_exit: Spring,
    speed: f32,
}

impl Motion {
    pub fn new(speed: AnimationSpeed) -> Motion {
        let k = speed.factor();
        let s = |d: f32, b: f32| Spring::new(d / k, b);
        Motion {
            quick: s(0.22, 0.0),
            smooth: s(0.42, 0.08),
            bouncy: s(0.55, 0.32),
            line_draw: s(0.5, 0.18),
            matched: s(0.65, 0.14),
            calm: rune::tok::motion::CALM,
            route_exit: s(0.15, 0.0),
            speed: k,
        }
    }

    /// The cast machine's timings (ARCHITECTURE §4), scaled by the animation speed.
    pub fn timings(&self, reduced: bool) -> Timings {
        let k = self.speed as f64;
        // Landing is one flight plus the longest start delay.
        let t = |flight: f32, delays: [f32; 3], settle: f64, spins: (u32, u32)| {
            let last = delays.iter().fold(0.0f32, |a, b| a.max(*b));
            Timing {
                landing: (flight + last) as f64 / k,
                flight: flight / self.speed,
                delays: delays.map(|d| d / self.speed),
                pulse: 0.14 / k,
                settle: settle / k,
                hold: 0.5,
                spins,
                jump: true,
            }
        };
        if reduced {
            let r = |landing: f64, settle: f64| Timing {
                landing,
                flight: 0.0,
                jump: false,
                delays: [0.0; 3],
                spins: (0, 0),
                ..t(0.0, [0.0; 3], settle, (0, 0))
            };
            return Timings {
                normal: r(0.25, 0.35),
                fast: r(0.15, 0.2),
            };
        }
        Timings {
            normal: t(0.50, [0.04, 0.10, 0.0], 0.30, (1, 2)),
            fast: t(0.36, [0.01, 0.04, 0.0], 0.16, (1, 1)),
        }
    }

    /// One hop as a keyframe sequence: a single time-driven parabola (up on `HOP_RISE`, down on
    /// `HOP_FALL`, meeting at the top with zero speed) that starts and ends exactly at rest, so
    /// there is nothing to retarget and nothing to overshoot. `apex_scale` swells the element at
    /// the top (1.0 for none). `serial` makes consecutive hops differ by a microsecond, so a
    /// repeat of the same hop restarts the track instead of being taken for the one playing.
    pub fn hop(
        &self,
        height: f32,
        apex_scale: f32,
        flight: f32,
        delay: f32,
        serial: u32,
    ) -> Sequence {
        let key = [height.to_bits(), apex_scale.to_bits(), flight.to_bits()];
        let beats = {
            let mut cache = HOPS.lock().unwrap_or_else(|e| e.into_inner());
            match cache.iter().find(|(k, _)| *k == key) {
                Some((_, beats)) => *beats,
                None => {
                    let half = flight as f64 / 2.0;
                    let beats: &'static [Beat] = Box::leak(Box::new([
                        Beat::new(0.0),
                        Beat::new(half)
                            .translate(0.0, -height)
                            .scale(apex_scale)
                            .easing(HOP_RISE),
                        Beat::new(2.0 * half).easing(HOP_FALL),
                    ]));
                    cache.push((key, beats));
                    beats
                }
            }
        };
        Sequence::new(beats).delay(delay as f64 + (serial % 2) as f64 * 1e-6)
    }

    /// The spin of a tossed coin: one tween over its whole flight (a single target, no retarget).
    pub fn spin(&self, flight: f32, delay: f32) -> Anim {
        Curve::tween(flight, SPIN).delay(delay)
    }

    /// The turn of a manual coin when its face is chosen.
    pub fn flip(&self) -> Anim {
        Curve::tween(FLIP_SECS / self.speed, SPIN).into()
    }
}

#[cfg(test)]
mod tests;
