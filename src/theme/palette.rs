//! Colour tokens (DESIGN §2). The only place colour literals live.

use rune::Color;
use std::sync::OnceLock;

/// One complete set of colours. `Color` is not const-constructible, so the sets are built once
/// and cached in statics (`Tokens::light`, `Tokens::dark`).
#[derive(Clone, Copy, Debug)]
pub struct Tokens {
    pub page: Color,
    pub sidebar: Color,
    pub surface: Color,
    pub surface_raised: Color,
    pub ink: Color,
    pub ink_muted: Color,
    pub ink_faint: Color,
    pub hairline: Color,
    pub accent: Color,
    pub accent_soft: Color,
    pub accent_ink: Color,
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
        page: c(0xF4EFE6),
        sidebar: c(0xECE5D8),
        surface: c(0xFBF8F2),
        surface_raised: c(0xFFFFFF),
        ink: c(0x1E1A15),
        ink_muted: c(0x6A6156),
        ink_faint: c(0x9B9183),
        hairline: c(0xE2D9CA),
        accent: c(0xB23A2B),
        accent_soft: c(0xF4DED7),
        accent_ink: c(0xFFFFFF),
        jade: c(0x3E7A65),
        selection: c(0xE7DDCC),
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
        page: c(0x121110),
        sidebar: c(0x0D0C0B),
        surface: c(0x1A1816),
        surface_raised: c(0x221F1B),
        ink: c(0xEEE7DA),
        ink_muted: c(0xA79E90),
        ink_faint: c(0x6E665B),
        hairline: c(0x2D2924),
        accent: c(0xE5664D),
        accent_soft: c(0x3A1F19),
        accent_ink: c(0x1A0E0B),
        jade: c(0x73B79D),
        selection: c(0x24211D),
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
