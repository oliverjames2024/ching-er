//! Inter (SIL OFL 1.1), embedded: regular, italic and semibold. Measures text with the same
//! shaper that krilla uses to draw it, so what is wrapped is what is printed.

use rustybuzz::{UnicodeBuffer, ttf_parser};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Face {
    Regular,
    Italic,
    Semibold,
}

const ALL: [Face; 3] = [Face::Regular, Face::Italic, Face::Semibold];

impl Face {
    fn index(self) -> usize {
        self as usize
    }

    fn bytes(self) -> &'static [u8] {
        match self {
            Face::Regular => include_bytes!("../../../assets/fonts/Inter-Regular.ttf"),
            Face::Italic => include_bytes!("../../../assets/fonts/Inter-Italic.ttf"),
            Face::Semibold => include_bytes!("../../../assets/fonts/Inter-SemiBold.ttf"),
        }
    }
}

/// Inter's vertical metrics in em (hhea ascender and descender), for placing baselines.
pub const ASCENT: f32 = 0.96875;
pub const DESCENT: f32 = 0.2412;

pub struct Fonts {
    buzz: [rustybuzz::Face<'static>; 3],
    parse: [ttf_parser::Face<'static>; 3],
    krilla: [krilla::text::Font; 3],
}

impl Fonts {
    pub fn load() -> Fonts {
        let buzz = ALL.map(|f| rustybuzz::Face::from_slice(f.bytes(), 0).expect("Inter parses"));
        let parse = ALL.map(|f| ttf_parser::Face::parse(f.bytes(), 0).expect("Inter parses"));
        let krilla = ALL
            .map(|f| krilla::text::Font::new(f.bytes().into(), 0).expect("Inter loads in krilla"));
        Fonts {
            buzz,
            parse,
            krilla,
        }
    }

    pub fn krilla(&self, face: Face) -> krilla::text::Font {
        self.krilla[face.index()].clone()
    }

    /// Whether the font has a glyph for `c`.
    pub fn has(&self, face: Face, c: char) -> bool {
        self.parse[face.index()].glyph_index(c).is_some()
    }

    /// Advance width of `text` in points at `size`, kerning included.
    pub fn width(&self, face: Face, size: f32, text: &str) -> f32 {
        if text.is_empty() {
            return 0.0;
        }
        let f = &self.buzz[face.index()];
        let mut buf = UnicodeBuffer::new();
        buf.push_str(text);
        buf.guess_segment_properties();
        let out = rustybuzz::shape(f, &[], buf);
        let units: i32 = out.glyph_positions().iter().map(|p| p.x_advance).sum();
        units as f32 * size / f.units_per_em() as f32
    }

    /// `text` with every character the font cannot draw replaced by U+FFFD (or `?`), so a
    /// question in another script prints as visible gaps rather than empty boxes.
    pub fn printable(&self, face: Face, text: &str) -> String {
        let fallback = if self.has(face, '\u{fffd}') {
            '\u{fffd}'
        } else {
            '?'
        };
        text.chars()
            .map(|c| {
                if c == '\n' || c == '\t' || self.has(face, c) {
                    c
                } else {
                    fallback
                }
            })
            .collect()
    }
}
