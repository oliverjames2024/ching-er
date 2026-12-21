use super::*;

/// WCAG contrast ratio from relative luminance (`Color` stores linear sRGB).
fn contrast(a: Color, b: Color) -> f32 {
    let (la, lb) = (a.luminance(), b.luminance());
    (la.max(lb) + 0.05) / (la.min(lb) + 0.05)
}

#[test]
fn contrast_requirements_hold_in_both_themes() {
    for (name, t) in [("light", Tokens::light()), ("dark", Tokens::dark())] {
        let checks = [
            ("ink on page", t.ink, t.page, 7.0),
            ("ink on surface", t.ink, t.surface, 7.0),
            ("ink_muted on page", t.ink_muted, t.page, 4.5),
            ("accent on page", t.accent, t.page, 4.5),
            ("accent on surface", t.accent, t.surface, 4.5),
        ];
        for (what, fg, bg, min) in checks {
            let r = contrast(fg, bg);
            assert!(r >= min, "{name}: {what} is {r:.2}:1, needs {min}:1");
        }
    }
}

/// The PDF export keeps its own copy of the light colours (`crates/ching-pdf/src/palette.rs`).
#[test]
fn the_pdf_palette_is_the_light_theme() {
    use ching_pdf::palette as pdf;
    let t = Tokens::light();
    let same = |theme: Color, p: pdf::Rgb| {
        let c = Color::srgb(((p.0 as u32) << 16) | ((p.1 as u32) << 8) | p.2 as u32);
        (c.luminance() - theme.luminance()).abs() < 1e-4
    };
    assert!(same(t.ink, pdf::INK));
    assert!(same(t.ink_muted, pdf::INK_MUTED));
    assert!(same(t.ink_faint, pdf::INK_FAINT));
    assert!(same(t.accent, pdf::ACCENT));
    assert!(same(t.selection, pdf::RULE));
    assert!(same(t.surface, pdf::PAPER));
}
