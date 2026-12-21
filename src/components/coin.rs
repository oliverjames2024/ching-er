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
use rune::{Anim, Color, El, Sequence, el, text};
use std::f32::consts::{PI, TAU};

const D: f32 = metrics::COIN;
const R: f32 = D / 2.0;
/// Side of the square hole (22 pt on a 96 pt coin).
const HOLE: f32 = D * (22.0 / 96.0);
/// Weight of the ring on the yin face (outer ring and the square outline).
const RING: f32 = D * (7.0 / 96.0);
/// The tallest hop (points); the stage reserves this much room above the coins.
pub const JUMP: f32 = 28.0;
/// Per-coin hop height as a fraction of `JUMP`, so the three never move in lockstep.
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

/// Everything a coin draws from. The cast screen fills it in per frame.
#[derive(Clone, Debug)]
pub struct CoinProps {
    pub key: String,
    /// 1-based coin number, for the accessible label.
    pub n: u8,
    /// Cumulative rotation about Y.
    pub angle: f32,
    /// The face that is (or will be) toward the viewer, for the label and Reduce Motion.
    pub shown: Coin,
    pub opacity: f32,
    /// How the angle animates (one tween over the whole flight).
    pub spin: Anim,
    /// The hop while a toss plays; `None` at rest.
    pub hop: Option<Sequence>,
}

impl CoinProps {
    pub fn new(key: impl Into<String>, n: u8, angle: f32, shown: Coin, spin: Anim) -> CoinProps {
        CoinProps {
            key: key.into(),
            n,
            angle,
            shown,
            opacity: 1.0,
            spin,
            hop: None,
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
    let face = |key: &str, face: Face, angle: f32, op: f32| {
        face_shape(th.c.ink, th.c.page, face)
            .key(format!("{}/{key}", p.key))
            .rotate_y(angle)
            .rotate_y_motion(p.spin)
            .opacity(op)
            .opacity_motion(th.motion.quick)
    };
    let mut body = el()
        .key(format!("{}/body", p.key))
        .size(D, D)
        .absolute(0.0, 0.0)
        .opacity(p.opacity)
        .opacity_motion(th.motion.quick)
        .child(face("plain", Face::Solid, solid_angle, solid_op))
        .child(face("inscribed", Face::Ring, ring_angle, ring_op));
    if let Some(hop) = p.hop {
        body = body.sequence(hop);
    }
    el().key(p.key.clone())
        .size(D, D)
        .role("image")
        .label(copy::coin_label(p.n, p.shown))
        .child(body)
}

/// The "?" coin of manual mode before a face is chosen: a faint ring and a "?".
pub fn coin_unset(th: &Theme, key: &str, n: u8) -> El {
    el().key(key.to_string())
        .size(D, D)
        .center()
        .role("button")
        .label(format!("Coin {n}: {}", copy::COIN_UNSET_LABEL))
        .child(
            el().size(D, D)
                .absolute(0.0, 0.0)
                .radius(R)
                .border(3.0, th.c.ink_faint.alpha(0.55)),
        )
        .child(
            text(copy::COIN_UNSET_HINT)
                .font(th.t.title)
                .color(th.c.ink_faint)
                .a11y_hidden(),
        )
}

/// Corner radius of the square hole and its outline.
fn hole_radius(side: f32) -> f32 {
    side * 0.09
}

/// One face, built from rounded rectangles so every edge gets the renderer's analytic
/// antialiasing. The hole is painted in `page`, the colour the coin sits on.
fn face_shape(ink: Color, page: Color, face: Face) -> El {
    let disc = el().size(D, D).absolute(0.0, 0.0).radius(R).center();
    match face {
        Face::Solid => disc
            .fill(ink)
            .child(el().size(HOLE, HOLE).radius(hole_radius(HOLE)).fill(page)),
        Face::Ring => {
            let frame = HOLE + 2.0 * RING;
            disc.border(RING, ink).child(
                el().size(frame, frame)
                    .radius(hole_radius(frame))
                    .border(RING, ink),
            )
        }
    }
}

#[cfg(test)]
mod tests;
