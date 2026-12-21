//! The flat two-face cash coin (DESIGN §5.1).
//!
//! A disc in the ink colour with a square hole. Yang (3) is solid; yin (2) is a ring with the
//! hole outlined, echoing solid and broken lines. The coin keeps a cumulative angle: the solid
//! face draws at `rotate_y(angle)` and the ring face at `rotate_y(angle + PI)`; Rune culls any
//! face turned past 90 degrees, so only the one toward the viewer shows. The cast machine owns
//! the angle and calls [`next_angle`].

use crate::copy;
use crate::theme::{Theme, metrics};
use iching::Coin;
use rune::{AnimExt, Color, El, FillRule, Path, Shape, el, text};
use std::f32::consts::{PI, TAU};

const D: f32 = metrics::COIN;
const R: f32 = D / 2.0;
/// Side of the square hole.
const HOLE: f32 = 22.0;
/// Weight of the ring on the yin face (outer ring and the square outline).
const RING: f32 = 7.0;
/// The tallest jump (negative y); the stage reserves this much room above the coins.
pub const JUMP: f32 = 52.0;
/// Scale at the top of the jump: a little closer to the viewer.
pub const APEX_SCALE: f32 = 1.1;
/// Per-coin jump height as a fraction of `JUMP`, so the three never move in lockstep.
pub const HEIGHTS: [f32; 3] = [0.88, 1.0, 0.76];

/// How a face is drawn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Face {
    /// Yang, 3: a filled disc.
    Solid,
    /// Yin, 2: an outlined ring.
    Ring,
}

impl Face {
    pub fn of(c: Coin) -> Face {
        match c {
            Coin::Plain => Face::Solid,
            Coin::Inscribed => Face::Ring,
        }
    }
}

/// The cumulative angle after tossing: `pairs` extra full turns, landing on `target`.
/// `old` must be a multiple of PI (every angle this function returns is).
pub fn next_angle(old: f32, target: Coin, pairs: u32) -> f32 {
    let base = old + TAU * pairs as f32;
    let want = match target {
        Coin::Plain => 0.0,
        Coin::Inscribed => PI,
    };
    base + (want - base).rem_euclid(TAU)
}

/// Everything a coin draws from. The cast machine fills it in per frame.
#[derive(Clone, Debug)]
pub struct CoinProps {
    pub key: String,
    /// 1-based coin number, for the accessible label.
    pub n: u8,
    /// Cumulative rotation about Y.
    pub angle: f32,
    /// The face that is (or will be) toward the viewer, for the label and Reduce Motion.
    pub shown: Coin,
    /// Vertical offset: 0 on the table, `-JUMP` at the top of the jump.
    pub lift: f32,
    /// Landing pulse scale (1.0 at rest).
    pub scale: f32,
    pub opacity: f32,
    /// Seconds to hold this coin's motion (its start delay).
    pub delay: f32,
    /// "Toss all" pace.
    pub fast: bool,
}

impl CoinProps {
    pub fn new(key: impl Into<String>, n: u8, angle: f32, shown: Coin) -> CoinProps {
        CoinProps {
            key: key.into(),
            n,
            angle,
            shown,
            lift: 0.0,
            scale: 1.0,
            opacity: 1.0,
            delay: 0.0,
            fast: false,
        }
    }
}

pub fn coin(th: &Theme, p: &CoinProps) -> El {
    let reduced = th.reduced_motion;
    let (solid_angle, ring_angle) = if reduced {
        (0.0, 0.0)
    } else {
        (p.angle, p.angle + PI)
    };
    let (solid_op, ring_op) = if reduced {
        match Face::of(p.shown) {
            Face::Solid => (1.0, 0.0),
            Face::Ring => (0.0, 1.0),
        }
    } else {
        (1.0, 1.0)
    };
    let spin = if p.fast {
        th.motion.coin_spin_fast
    } else {
        th.motion.coin_spin
    };
    let face = |key: &str, face: Face, angle: f32, op: f32| {
        face_shape(th.c.ink, face)
            .key(format!("{}/{key}", p.key))
            .rotate_y(angle)
            .rotate_y_motion(spin.delay(p.delay))
            .opacity(op)
            .opacity_motion(th.motion.quick)
    };
    let hop = if p.fast {
        th.motion.coin_hop_fast
    } else {
        th.motion.coin_hop
    };
    el().key(p.key.clone())
        .size(D, D)
        .role("image")
        .label(copy::coin_label(p.n, p.shown))
        .child(
            el().key(format!("{}/body", p.key))
                .size(D, D)
                .absolute(0.0, 0.0)
                .offset(0.0, p.lift)
                .offset_motion(hop.delay(p.delay))
                .scale(p.scale)
                .scale_motion(hop.delay(p.delay))
                .opacity(p.opacity)
                .opacity_motion(th.motion.quick)
                .child(face("plain", Face::Solid, solid_angle, solid_op))
                .child(face("inscribed", Face::Ring, ring_angle, ring_op)),
        )
}

/// The "?" coin of manual mode before a face is chosen: a faint ring and a "?".
pub fn coin_unset(th: &Theme, key: &str, n: u8) -> El {
    let ring = Shape::new().fill_path_with(
        &ring_path(R, 3.0),
        FillRule::EvenOdd,
        th.c.ink_faint.alpha(0.55),
    );
    el().key(key.to_string())
        .size(D, D)
        .center()
        .role("button")
        .label(format!("Coin {n}: {}", copy::COIN_UNSET_LABEL))
        .child(el().size(D, D).absolute(0.0, 0.0).shape(ring))
        .child(
            text(copy::COIN_UNSET_HINT)
                .font(th.t.title)
                .color(th.c.ink_faint)
                .a11y_hidden(),
        )
}

/// A closed polygon approximating a circle (SVG arcs leave specks in compound fills).
fn circle(path: Path, r: f32) -> Path {
    let mut path = path;
    for i in 0..120 {
        let a = i as f32 * TAU / 120.0;
        let pt = [R + r * a.cos(), R + r * a.sin()];
        path = if i == 0 {
            path.move_to(pt)
        } else {
            path.line_to(pt)
        };
    }
    path.close()
}

/// A square of side `side` centred on the coin with slightly rounded corners.
fn square(path: Path, side: f32) -> Path {
    let (lo, hi, k) = (R - side / 2.0, R + side / 2.0, 1.2);
    path.move_to([lo + k, lo])
        .line_to([hi - k, lo])
        .line_to([hi, lo + k])
        .line_to([hi, hi - k])
        .line_to([hi - k, hi])
        .line_to([lo + k, hi])
        .line_to([lo, hi - k])
        .line_to([lo, lo + k])
        .close()
}

/// An annulus of outer radius `r` and weight `w`.
fn ring_path(r: f32, w: f32) -> Path {
    circle(circle(Path::new(), r - 0.5), r - w - 0.5)
}

fn solid_path() -> Path {
    square(circle(Path::new(), R - 0.5), HOLE)
}

fn ring_face_path() -> Path {
    let rings = ring_path(R, RING);
    square(square(rings, HOLE + 2.0 * RING), HOLE)
}

/// One face as a flat vector shape in `ink`.
fn face_shape(ink: Color, face: Face) -> El {
    let path = match face {
        Face::Solid => solid_path(),
        Face::Ring => ring_face_path(),
    };
    let shape = Shape::new().fill_path_with(&path, FillRule::EvenOdd, ink);
    el().size(D, D).absolute(0.0, 0.0).shape(shape)
}

#[cfg(test)]
mod tests;
