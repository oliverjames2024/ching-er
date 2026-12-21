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
            ("accent_ink on accent", t.accent_ink, t.accent, 4.5),
        ];
        for (what, fg, bg, min) in checks {
            let r = contrast(fg, bg);
            assert!(r >= min, "{name}: {what} is {r:.2}:1, needs {min}:1");
        }
    }
}
