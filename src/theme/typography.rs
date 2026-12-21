//! Text styles (DESIGN §3).

use crate::state::TextSize;
use rune::tok::{Family, TextStyle};

/// Iowan Old Style (macOS), Charter (macOS), Georgia (Windows, and macOS), then the embedded
/// Source Serif 4 (`theme::fonts`) for Linux and anywhere else none of them is installed.
const SERIF: Family = Family::Named("Iowan Old Style, Charter, Georgia, Source Serif 4");

/// Every text style. `body_serif` depends on the reading text size setting.
#[derive(Clone, Copy, Debug)]
pub struct Typography {
    pub display: TextStyle,
    pub display_italic: TextStyle,
    pub title: TextStyle,
    pub headline: TextStyle,
    pub body_serif: TextStyle,
    /// The 15 pt serif used by the guidance callout (fixed, independent of the text size).
    pub callout: TextStyle,
    pub ui: TextStyle,
    pub ui_strong: TextStyle,
    pub meta: TextStyle,
    /// Pane header title (DESIGN §7).
    pub pane_title: TextStyle,
    pub section: TextStyle,
}

impl Typography {
    pub fn new(size: TextSize) -> Typography {
        let body = match size {
            TextSize::Small => TextStyle::new(15.0, 400.0).lh(24.0),
            TextSize::Medium => TextStyle::new(16.0, 400.0).lh(26.0),
            TextSize::Large => TextStyle::new(18.0, 400.0).lh(29.0),
        };
        Typography {
            display: TextStyle::new(30.0, 500.0)
                .lh(38.0)
                .tracking(-0.3)
                .family(SERIF),
            display_italic: TextStyle::new(26.0, 400.0)
                .lh(34.0)
                .tracking(-0.2)
                .family(SERIF)
                .italic(),
            title: TextStyle::new(20.0, 500.0)
                .lh(28.0)
                .tracking(-0.1)
                .family(SERIF),
            headline: TextStyle::new(15.0, 600.0).lh(20.0),
            body_serif: body.family(SERIF),
            callout: TextStyle::new(15.0, 400.0).lh(24.0).family(SERIF),
            ui: TextStyle::new(13.0, 440.0).lh(18.0),
            ui_strong: TextStyle::new(13.0, 560.0).lh(18.0),
            meta: TextStyle::new(11.5, 450.0).lh(14.0),
            pane_title: TextStyle::new(17.0, 600.0).lh(22.0).tracking(-0.2),
            section: TextStyle::new(13.0, 560.0).lh(18.0),
        }
    }
}
