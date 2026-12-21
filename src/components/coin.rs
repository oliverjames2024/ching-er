//! The two-face 3-D bronze cash coin (DESIGN §5.1).
//!
//! The coin keeps a cumulative angle. The plain face draws at `rotate_y(angle)` and the
//! inscribed face at `rotate_y(angle + PI)`; Rune culls any face turned past 90 degrees, so only
//! the one toward the viewer shows. The cast machine owns the angle and calls [`next_angle`].

use crate::copy;
use crate::theme::{Theme, metrics};
use iching::Coin;
use rune::{AnimExt, Color, El, FillRule, LineCap, Path, Shadow, Shape, ShapeGradient, el, text};
use std::f32::consts::{PI, TAU};

const D: f32 = metrics::COIN;
const R: f32 = D / 2.0;
/// Height of the jump (negative y).
pub const JUMP: f32 = 56.0;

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
    /// Seconds to hold this coin's motion (the 70 ms stagger).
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
    let air = (-p.lift / JUMP).clamp(0.0, 1.0);
    let shadow_scale = 1.0 - 0.4 * air;
    let shadow = el()
        .key(format!("{}/shadow", p.key))
        .size(D * 0.7, 10.0)
        .absolute(D * 0.15, D - 4.0)
        .radius(5.0)
        .box_shadow(Shadow {
            x: 0.0,
            y: 2.0,
            blur: 10.0,
            spread: 0.0,
            color: th.c.shadow,
            inset: false,
        })
        .scale(shadow_scale)
        .scale_motion(th.motion.coin_rise)
        .opacity(1.0 - 0.6 * air)
        .opacity_motion(th.motion.coin_rise);

    let reduced = th.reduced_motion;
    let (plain_angle, inscribed_angle) = if reduced {
        (0.0, 0.0)
    } else {
        (p.angle, p.angle + PI)
    };
    let (plain_op, inscribed_op) = if reduced {
        match p.shown {
            Coin::Plain => (1.0, 0.0),
            Coin::Inscribed => (0.0, 1.0),
        }
    } else {
        (1.0, 1.0)
    };
    let flip = if p.fast {
        th.motion.coin_flip_fast
    } else {
        th.motion.coin_flip
    };
    let face = |key: &str, angle: f32, op: f32, inscribed: bool| {
        face_shape(th, inscribed)
            .key(format!("{}/{key}", p.key))
            .rotate_y(angle)
            .rotate_y_motion(flip.delay(p.delay))
            .opacity(op)
            .opacity_motion(th.motion.quick)
    };
    el().key(p.key.clone())
        .size(D, D)
        .role("image")
        .label(copy::coin_label(p.n, p.shown))
        .child(shadow)
        .child(
            el().key(format!("{}/body", p.key))
                .size(D, D)
                .absolute(0.0, 0.0)
                .offset(0.0, p.lift)
                .offset_motion(th.motion.coin_rise.delay(p.delay))
                .scale(p.scale)
                .scale_motion(th.motion.bouncy)
                .opacity(p.opacity)
                .opacity_motion(th.motion.quick)
                .child(face("plain", plain_angle, plain_op, false))
                .child(face("inscribed", inscribed_angle, inscribed_op, true)),
        )
}

/// The "?" coin of manual mode before a face is chosen: a flat disc with a dashed ring.
pub fn coin_unset(th: &Theme, key: &str, n: u8) -> El {
    el().key(key.to_string())
        .size(D, D)
        .radius(R)
        .fill(th.c.surface)
        .border(1.5, th.c.hairline)
        .border_dash(5.0, 4.0)
        .center()
        .role("button")
        .label(format!("Coin {n}: {}", copy::COIN_UNSET_LABEL))
        .child(
            text(copy::COIN_UNSET_HINT)
                .font(th.t.title)
                .color(th.c.ink_faint)
                .a11y_hidden(),
        )
}

fn circle(cx: f32, cy: f32, r: f32) -> String {
    format!(
        "M {} {cy} A {r} {r} 0 1 0 {} {cy} A {r} {r} 0 1 0 {} {cy} Z",
        cx - r,
        cx + r,
        cx - r
    )
}

/// A rounded square of side `side` centred on `(cx, cy)`.
fn square(cx: f32, cy: f32, side: f32, r: f32) -> String {
    let (x, y) = (cx - side / 2.0, cy - side / 2.0);
    let (x2, y2) = (x + side, y + side);
    format!(
        "M {} {y} H {} A {r} {r} 0 0 1 {x2} {} V {} A {r} {r} 0 0 1 {} {y2} H {} \
         A {r} {r} 0 0 1 {x} {} V {} A {r} {r} 0 0 1 {} {y} Z",
        x + r,
        x2 - r,
        y + r,
        y2 - r,
        x2 - r,
        x + r,
        y2 - r,
        y + r,
        x + r
    )
}

/// An engraved stroke: a dark line with a light line offset toward the light (top-left).
/// `path(dx, dy)` builds the path shifted by `(dx, dy)`.
fn engraved(s: Shape, th: &Theme, path: impl Fn(f32, f32) -> String, width: f32) -> Shape {
    let c = &th.c;
    s.stroke_svg(
        &path(0.6, 0.6),
        width,
        LineCap::Round,
        c.coin_hi.alpha(0.55),
    )
    .stroke_svg(
        &path(-0.4, -0.4),
        width,
        LineCap::Round,
        c.coin_ink.alpha(0.35),
    )
}

fn mark(s: Shape, th: &Theme, cx: f32, cy: f32, vertical: bool) -> Shape {
    let (w, h) = if vertical { (4.5, 12.0) } else { (12.0, 4.5) };
    let rect = |dx: f32, dy: f32| [cx - w / 2.0 + dx, cy - h / 2.0 + dy, w, h];
    s.rounded_rect(rect(0.6, 0.6), 2.0, th.c.coin_hi.alpha(0.5))
        .rounded_rect(rect(0.0, 0.0), 2.0, th.c.coin_ink.alpha(0.85))
}

/// One face as a vector shape: bronze disc with a true square cut-out, rims and marks.
fn face_shape(th: &Theme, inscribed: bool) -> El {
    let c = &th.c;
    // Polygonal disc: SVG arcs in a gradient compound fill left specks near the highlight.
    let mut body = Path::new();
    for i in 0..120 {
        let a = i as f32 * TAU / 120.0;
        let pt = [R + (R - 0.5) * a.cos(), R + (R - 0.5) * a.sin()];
        body = if i == 0 {
            body.move_to(pt)
        } else {
            body.line_to(pt)
        };
    }
    let (lo, hi, k) = (R - 11.0, R + 11.0, 1.2);
    let body = body
        .close()
        .move_to([lo + k, lo])
        .line_to([hi - k, lo])
        .line_to([hi, lo + k])
        .line_to([hi, hi - k])
        .line_to([hi - k, hi])
        .line_to([lo + k, hi])
        .line_to([lo, hi - k])
        .line_to([lo, lo + k])
        .close();
    let gradient = ShapeGradient::radial(
        [D * 0.3, D * 0.3],
        D * 0.82,
        [(0.0, c.coin_hi), (0.5, c.coin_mid), (1.0, c.coin_lo)],
    );
    let mut s = Shape::new().fill_path_gradient_with(&body, FillRule::EvenOdd, gradient);
    // Outer edge: a darker lip, then the engraved inner rim ring (3 pt, inset 5 pt).
    s = s.stroke_svg(
        &circle(R, R, R - 1.0),
        1.5,
        LineCap::Round,
        c.coin_lo.alpha(0.7),
    );
    s = engraved(s, th, |x, y| circle(R + x, R + y, R - 6.5), 3.0);
    // Raised square rim around the hole.
    s = engraved(s, th, |x, y| square(R + x, R + y, 30.0, 3.0), 2.0);
    if inscribed {
        let d = 28.0;
        s = mark(s, th, R, R - d, false);
        s = mark(s, th, R + d, R, true);
        s = mark(s, th, R, R + d, false);
        s = mark(s, th, R - d, R, true);
    }
    let hole_edge: Color = c.coin_lo.alpha(0.6);
    s = s.stroke_svg(&square(R, R, 22.0, 2.0), 1.0, LineCap::Round, hole_edge);
    el().size(D, D).absolute(0.0, 0.0).shape(s)
}
