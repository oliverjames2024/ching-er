//! Page size and the grid every page shares.

/// Paper. A4 unless the user's region uses US Letter (US, Canada and a few neighbours).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Paper {
    #[default]
    A4,
    Letter,
}

impl Paper {
    /// Width and height in points.
    pub fn size(self) -> (f32, f32) {
        match self {
            Paper::A4 => (595.276, 841.89),
            Paper::Letter => (612.0, 792.0),
        }
    }

    /// The paper for a BCP 47 or POSIX locale such as `en-US`, `en_CA.UTF-8` or `fr-CA`.
    /// An unreadable or empty locale gives A4.
    pub fn for_locale(locale: &str) -> Paper {
        let region = locale
            .split(['.', '@'])
            .next()
            .unwrap_or("")
            .split(['-', '_'])
            .skip(1)
            .map(str::to_ascii_uppercase)
            .find(|p| p.len() == 2 && p.chars().all(|c| c.is_ascii_alphabetic()));
        match region.as_deref() {
            Some("US" | "CA" | "MX" | "CL" | "CO" | "VE" | "PH" | "GT" | "CR" | "PR") => {
                Paper::Letter
            }
            _ => Paper::A4,
        }
    }
}

/// Where things go on a page, in points from the top left.
#[derive(Clone, Copy, Debug)]
pub struct Geom {
    pub width: f32,
    pub height: f32,
    /// Left edge of the content.
    pub left: f32,
    pub content_w: f32,
    /// First and last y of the flow.
    pub top: f32,
    pub bottom: f32,
    /// The text column of a passage, right of its label column.
    pub text_x: f32,
    pub text_w: f32,
    /// Baseline of the footer.
    pub footer_y: f32,
}

pub const MARGIN_X: f32 = 64.0;
pub const MARGIN_TOP: f32 = 62.0;
pub const MARGIN_BOTTOM: f32 = 76.0;
/// Width of the label column (Judgment, line names) and the gutter after it.
pub const LABEL_W: f32 = 120.0;
pub const LABEL_GAP: f32 = 24.0;

impl Geom {
    pub fn new(paper: Paper) -> Geom {
        let (width, height) = paper.size();
        let text_x = MARGIN_X + LABEL_W + LABEL_GAP;
        Geom {
            width,
            height,
            left: MARGIN_X,
            content_w: width - 2.0 * MARGIN_X,
            top: MARGIN_TOP,
            bottom: height - MARGIN_BOTTOM,
            text_x,
            text_w: width - MARGIN_X - text_x,
            footer_y: height - 40.0,
        }
    }
}
