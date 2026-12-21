//! Springs (DESIGN §6). The only place `Spring::new` appears.

use crate::state::AnimationSpeed;
use rune::Spring;

/// Durations (seconds) that drive the cast state machine. Spring durations are the same numbers.
#[derive(Clone, Copy, Debug)]
pub struct Timing {
    /// Toss pressed until the last coin has landed (flight plus the two stagger gaps).
    pub landing: f64,
    /// Start delay of each coin (seconds), so the three never move in lockstep.
    pub delays: [f32; 3],
    /// When the coins start to come down, from the toss.
    pub fall_at: f64,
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
    /// Coin rotate_y: a quick spin that settles without a visible wobble.
    pub coin_spin: Spring,
    /// `coin_spin` for "Toss all".
    pub coin_spin_fast: Spring,
    /// Coin hop (offset and apex scale): pops up, lands with a tiny settle bounce.
    pub coin_hop: Spring,
    /// `coin_hop` for "Toss all".
    pub coin_hop_fast: Spring,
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
            coin_spin: s(0.44, 0.04),
            coin_spin_fast: s(0.30, 0.04),
            coin_hop: s(0.30, 0.2),
            coin_hop_fast: s(0.21, 0.15),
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
        let t =
            |landing: f64, delays: [f32; 3], fall: f64, settle: f64, spins: (u32, u32)| Timing {
                landing: landing / k,
                delays: delays.map(|d| d / self.speed),
                fall_at: fall / k,
                pulse: 0.14 / k,
                settle: settle / k,
                hold: 0.5,
                spins,
                jump: true,
            };
        if reduced {
            let r = |landing: f64, settle: f64| Timing {
                jump: false,
                delays: [0.0; 3],
                spins: (0, 0),
                ..t(landing, [0.0; 3], landing, settle, (0, 0))
            };
            return Timings {
                normal: r(0.25, 0.35),
                fast: r(0.15, 0.2),
            };
        }
        Timings {
            normal: t(0.60, [0.03, 0.09, 0.0], 0.22, 0.30, (1, 2)),
            fast: t(0.40, [0.01, 0.04, 0.0], 0.14, 0.16, (1, 1)),
        }
    }
}
