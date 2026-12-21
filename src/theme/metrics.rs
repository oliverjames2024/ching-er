//! Space, size, radius and elevation (DESIGN §4).

use super::palette::Tokens;
use rune::{Color, Shadow};

pub const SIDEBAR_W: f32 = 248.0;
/// Page padding inside the content panel (DESIGN §7).
pub const PAGE_PAD_X: f32 = 32.0;
pub const PAGE_PAD_X_NARROW: f32 = 24.0;
pub const PAGE_PAD_TOP: f32 = 8.0;
pub const PAGE_PAD_BOTTOM: f32 = 48.0;
/// Fixed pane header height, and the margin around the raised content panel.
pub const PANE_HEADER_H: f32 = 56.0;
pub const PANE_PAD_X: f32 = 24.0;
pub const PANEL_MARGIN: f32 = 8.0;
/// Where the sidebar content starts, below the traffic lights.
pub const SIDEBAR_TOP: f32 = 40.0;
pub const SIDEBAR_PAD: f32 = 8.0;
/// Library tile (SPEC §5): minimum width, height and the gap between tiles.
pub const TILE_W: f32 = 132.0;
pub const TILE_H: f32 = 148.0;
pub const TILE_GAP: f32 = 12.0;
pub const READING_MAX_W: f32 = 720.0;
pub const CAST_MAX_W: f32 = 880.0;
pub const SECTION_GAP: f32 = 32.0;
pub const BLOCK_GAP: f32 = 16.0;
pub const ROW_H: f32 = 52.0;
pub const NAV_H: f32 = 32.0;

pub const RADIUS_SM: f32 = 4.0;
pub const RADIUS_MD: f32 = 8.0;
pub const RADIUS_LG: f32 = 12.0;
pub const RADIUS_XL: f32 = 16.0;

/// Coin diameter on the cast stage.
pub const COIN: f32 = 96.0;
pub const FIG_LG: f32 = 200.0;
pub const FIG_MD: f32 = 168.0;
pub const FIG_SM: f32 = 120.0;
pub const FIG_XS: f32 = 56.0;

/// The allowed spacing scale.
pub const SPACE: [f32; 12] = [
    2.0, 4.0, 6.0, 8.0, 12.0, 16.0, 20.0, 24.0, 32.0, 40.0, 48.0, 64.0,
];

fn sh(x: f32, y: f32, blur: f32, spread: f32, color: Color) -> Shadow {
    Shadow {
        x,
        y,
        blur,
        spread,
        color,
        inset: false,
    }
}

/// Elevation shadow layers, ready for `El::box_shadow` (call it once per layer).
pub fn e1(t: &Tokens) -> [Shadow; 1] {
    [sh(0.0, 1.0, 2.0, 0.0, t.shadow)]
}

pub fn e2(t: &Tokens) -> [Shadow; 2] {
    [
        sh(0.0, 6.0, 18.0, -6.0, t.shadow),
        sh(0.0, 1.0, 3.0, 0.0, t.shadow),
    ]
}

pub fn e3(t: &Tokens) -> [Shadow; 1] {
    [sh(0.0, 24.0, 48.0, -12.0, t.shadow)]
}
