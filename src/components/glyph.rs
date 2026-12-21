//! Small drawn trigram and hexagram glyphs. They replace the Unicode symbols (☵ ䷂), which the
//! fallback font renders tiny and blurry; the Unicode text is kept for the clipboard and exports.

use super::line::bar;
use crate::theme::Theme;
use crate::theme::metrics;
use iching::Library;
use iching::{Bits, Hexagram, Trigram};
use rune::{Color, El, TextStyle, col, row, text};

/// A trigram: three lines, top first, `width` wide (about 14 pt), in `ink_muted`.
pub fn trigram_glyph(th: &Theme, t: &Trigram, width: f32) -> El {
    let (h, gap) = (width * 0.16, width * 0.15);
    let mut stack = col().w(width).gap(gap);
    for i in (0..3).rev() {
        stack = stack.child(bar(
            t.bits.line(i + 1),
            width,
            h,
            width * 0.2,
            th.c.ink_muted,
        ));
    }
    stack.role("image").label(t.image.clone())
}

/// A hexagram as a tiny figure: six lines, top first.
pub fn hexagram_glyph(bits: Bits, width: f32, ink: Color) -> El {
    let (h, gap) = (width * 0.11, width * 0.085);
    let mut stack = col().w(width).gap(gap).a11y_hidden();
    for i in (1..=6).rev() {
        stack = stack.child(bar(bits.line(i), width, h, width * 0.18, ink));
    }
    stack
}

/// "[☵] Water over [☳] Thunder" with drawn trigrams (upper first).
pub fn trigram_caption(
    th: &Theme,
    lib: &Library,
    hex: &Hexagram,
    font: TextStyle,
    glyph_w: f32,
) -> El {
    let (u, l) = (lib.trigram(hex.upper), lib.trigram(hex.lower));
    let part = |t: &Trigram, tail: &str| {
        row()
            .items_center()
            .gap(metrics::SPACE[2])
            .child(trigram_glyph(th, t, glyph_w))
            .child(
                text(format!("{}{tail}", t.image))
                    .font(font)
                    .color(th.c.ink_muted),
            )
    };
    row()
        .items_center()
        .gap(metrics::SPACE[2])
        .child(part(u, " over"))
        .child(part(l, ""))
}

/// "Lower: [☳] Thunder".
pub fn lower_caption(th: &Theme, t: &Trigram) -> El {
    row()
        .items_center()
        .gap(metrics::SPACE[2])
        .child(text("Lower:").font(th.t.meta).color(th.c.ink_muted))
        .child(trigram_glyph(th, t, TRIGRAM_W))
        .child(text(t.image.clone()).font(th.t.meta).color(th.c.ink_muted))
}

/// Width of a trigram glyph in captions.
pub const TRIGRAM_W: f32 = 14.0;
