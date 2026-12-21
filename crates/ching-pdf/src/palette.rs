//! The PDF's colours: the app's light theme on white paper.
//!
//! These are the light-theme values of `src/theme/palette.rs` (`ink`, `ink_muted`, `ink_faint`,
//! `accent`, `accent_changed`, `selection`), written once here because this crate cannot see the
//! app. `accent_changed` is the theme's `accent` at 55% already blended over white, since a PDF
//! prints on paper, not over a card. A test in the app compares them with the theme.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rgb(pub u8, pub u8, pub u8);

impl Rgb {
    pub const fn hex(v: u32) -> Rgb {
        Rgb((v >> 16) as u8, (v >> 8) as u8, v as u8)
    }

    /// `self` at `alpha` (0 to 1) over `base`.
    pub fn over(self, base: Rgb, alpha: f32) -> Rgb {
        let mix = |a: u8, b: u8| (a as f32 * alpha + b as f32 * (1.0 - alpha)).round() as u8;
        Rgb(
            mix(self.0, base.0),
            mix(self.1, base.1),
            mix(self.2, base.2),
        )
    }
}

pub const PAPER: Rgb = Rgb::hex(0xFFFFFF);
pub const INK: Rgb = Rgb::hex(0x18181B);
pub const INK_MUTED: Rgb = Rgb::hex(0x6B6B71);
pub const INK_FAINT: Rgb = Rgb::hex(0xA3A3A8);
pub const ACCENT: Rgb = Rgb::hex(0xB5382A);
/// The theme's hairline tone (`selection`), used for the rules between passages.
pub const RULE: Rgb = Rgb::hex(0xE4E4E1);

/// A line that changed, in the relating figure: `accent` at 55% over the paper.
pub fn accent_changed() -> Rgb {
    ACCENT.over(PAPER, 0x8C as f32 / 255.0)
}
