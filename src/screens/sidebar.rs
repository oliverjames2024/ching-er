//! A plain sidebar column (M5 builds the real one): `sidebar` colour, room for the traffic lights.

use crate::theme::{Theme, metrics};
use rune::{El, col};

pub fn sidebar(th: &Theme) -> El {
    col()
        .key("sidebar")
        .w(metrics::SIDEBAR_W)
        .h_full()
        .fill(th.c.sidebar)
        .window_drag()
}
