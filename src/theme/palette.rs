//! Colour tokens (DESIGN §2). The only place colour literals live.

use rune::Color;
use std::sync::OnceLock;

/// One complete set of colours. `Color` is not const-constructible, so the sets are built once
/// and cached in statics (`Tokens::light`, `Tokens::dark`).
#[derive(Clone, Copy, Debug)]
pub struct Tokens {
    pub page: Color,
    pub sidebar: Color,
    // Spec tokens the contrast test reads; cards paint their own gradient (`theme::surface`).
    #[cfg_attr(not(test), allow(dead_code))]
    pub surface: Color,
    pub ink: Color,
    pub ink_muted: Color,
    pub ink_faint: Color,
    pub divider: Color,
    pub accent: Color,
    /// A line that changed, in the relating figure: secondary to `accent`.
    pub accent_changed: Color,
    pub jade: Color,
    pub selection: Color,
    pub hover: Color,
    pub coin_hi: Color,
    pub coin_mid: Color,
    pub coin_lo: Color,
    pub coin_ink: Color,
    pub shadow: Color,
}

fn c(rgb: u32) -> Color {
    Color::srgb(rgb)
}

fn ca(rgba: u32) -> Color {
    Color::srgba(rgba)
}

fn build_light() -> Tokens {
    Tokens {
        page: c(0xF5F5F3),
        sidebar: c(0xEDEDEA),
        surface: c(0xFFFFFF),
        ink: c(0x18181B),
        ink_muted: c(0x6B6B71),
        ink_faint: c(0xA3A3A8),
        divider: ca(0x0000000D),
        accent: c(0xB5382A),
        accent_changed: ca(0xB5382A8C),
        jade: c(0x3E7A65),
        selection: c(0xE4E4E1),
        hover: ca(0x0000000A),
        coin_hi: c(0xE8C77E),
        coin_mid: c(0xB98B3E),
        coin_lo: c(0x7A5722),
        coin_ink: c(0x5A3F17),
        shadow: ca(0x3A2A1420),
    }
}

fn build_dark() -> Tokens {
    Tokens {
        page: c(0x111112),
        sidebar: c(0x0B0B0C),
        surface: c(0x1B1B1D),
        ink: c(0xEDEDEF),
        ink_muted: c(0xA1A1A8),
        ink_faint: c(0x626268),
        divider: ca(0xFFFFFF0F),
        accent: c(0xEA6752),
        // Accent blended halfway to `ink`: alpha over the dark page turned muddy brown.
        accent_changed: c(0xEBAAA0),
        jade: c(0x73B79D),
        selection: c(0x252528),
        hover: ca(0xFFFFFF0D),
        coin_hi: c(0xD9B46A),
        coin_mid: c(0xA87C35),
        coin_lo: c(0x5E431A),
        coin_ink: c(0x3E2B10),
        shadow: ca(0x00000066),
    }
}

impl Tokens {
    pub fn light() -> &'static Tokens {
        static T: OnceLock<Tokens> = OnceLock::new();
        T.get_or_init(build_light)
    }

    pub fn dark() -> &'static Tokens {
        static T: OnceLock<Tokens> = OnceLock::new();
        T.get_or_init(build_dark)
    }

    pub fn get(dark: bool) -> &'static Tokens {
        if dark { Self::dark() } else { Self::light() }
    }
}

#[cfg(test)]
mod tests;
