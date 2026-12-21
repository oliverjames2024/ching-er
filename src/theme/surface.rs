//! The card surface recipe (DESIGN §2): a faint diagonal gradient fill plus a 1 pt diagonal
//! gradient rim, lit at the top-left. The only place these literals live.

use super::Theme;
use rune::{Color, El, Shadow};
use std::f32::consts::FRAC_PI_4;

/// CSS angle 3π/4: toward the bottom-right.
const ANGLE: f32 = 3.0 * FRAC_PI_4;

fn fill_stops(dark: bool) -> [(f32, Color); 2] {
    if dark {
        [(0.0, Color::srgb(0x1D1D20)), (1.0, Color::srgb(0x19191B))]
    } else {
        [(0.0, Color::srgb(0xFFFFFF)), (1.0, Color::srgb(0xFBFBFA))]
    }
}

fn rim_stops(dark: bool) -> [(f32, Color); 3] {
    if dark {
        [
            (0.0, Color::srgba(0xFFFFFF1F)),
            (0.45, Color::srgba(0xFFFFFF0A)),
            (1.0, Color::srgba(0xFFFFFF05)),
        ]
    } else {
        [
            (0.0, Color::srgba(0x0000001C)),
            (0.5, Color::srgba(0x0000000C)),
            (1.0, Color::srgba(0x00000010)),
        ]
    }
}

/// Fill and rim only (no radius or clipping), for elements that set those themselves.
pub fn surface(el: El, th: &Theme) -> El {
    el.linear_gradient(ANGLE, fill_stops(th.dark))
        .border_linear_gradient(1.0, ANGLE, rim_stops(th.dark))
}

/// A card: the recipe at radius `lg`.
pub fn card(el: El, th: &Theme) -> El {
    surface(el, th).radius(super::metrics::RADIUS_LG)
}

/// The raised content panel (DESIGN §7): the card rim at radius `xl`, plus a soft shadow in
/// light mode only (in dark the panel reads as lifted because `page` is lighter than the
/// window). The caller sets the fill and the clip.
pub fn panel(el: El, th: &Theme) -> El {
    let el = el
        .border_linear_gradient(1.0, ANGLE, rim_stops(th.dark))
        .radius(super::metrics::RADIUS_XL);
    if th.dark {
        return el;
    }
    let shadow = |y: f32, blur: f32, spread: f32, color: Color| Shadow {
        x: 0.0,
        y,
        blur,
        spread,
        color,
        inset: false,
    };
    el.box_shadow(shadow(1.0, 2.0, 0.0, Color::srgba(0x00000008)))
        .box_shadow(shadow(8.0, 24.0, -8.0, Color::srgba(0x0000000F)))
}
