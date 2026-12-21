//! Springs (DESIGN §6). The only place `Spring::new` appears.

use crate::state::AnimationSpeed;
use rune::Spring;

/// All springs, with durations already divided by the animation speed factor.
#[derive(Clone, Copy, Debug)]
pub struct Motion {
    pub quick: Spring,
    pub smooth: Spring,
    pub bouncy: Spring,
    pub coin_flip: Spring,
    /// `coin_flip` for "Toss all" (duration x 0.55).
    pub coin_flip_fast: Spring,
    pub coin_rise: Spring,
    pub line_draw: Spring,
    pub matched: Spring,
    pub calm: Spring,
    /// Fade used instead of spatial motion under Reduce Motion (seconds, speed-scaled).
    pub fade_s: f32,
}

impl Motion {
    pub fn new(speed: AnimationSpeed) -> Motion {
        let k = speed.factor();
        let s = |d: f32, b: f32| Spring::new(d / k, b);
        Motion {
            quick: s(0.22, 0.0),
            smooth: s(0.42, 0.08),
            bouncy: s(0.55, 0.32),
            coin_flip: s(0.95, 0.12),
            coin_flip_fast: s(0.95 * 0.55, 0.12),
            coin_rise: s(0.45, 0.0),
            line_draw: s(0.5, 0.18),
            matched: s(0.65, 0.14),
            calm: rune::tok::motion::CALM,
            fade_s: 0.2 / k,
        }
    }
}
